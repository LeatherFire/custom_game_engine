// Tek iş parçacıklı karşılaştırma için Jolt köprüsü. Oyuncuya bağlanmaz.
#include <Jolt/Jolt.h>
#include <Jolt/Core/Factory.h>
#include <Jolt/Core/JobSystemSingleThreaded.h>
#include <Jolt/Core/TempAllocator.h>
#include <Jolt/Physics/Body/BodyCreationSettings.h>
#include <Jolt/Physics/Collision/BroadPhase/BroadPhaseLayerInterfaceTable.h>
#include <Jolt/Physics/Collision/BroadPhase/ObjectVsBroadPhaseLayerFilterTable.h>
#include <Jolt/Physics/Collision/ObjectLayerPairFilterTable.h>
#include <Jolt/Physics/Collision/Shape/BoxShape.h>
#include <Jolt/Physics/Collision/Shape/SphereShape.h>
#include <Jolt/Physics/PhysicsSystem.h>
#include <Jolt/RegisterTypes.h>

#include <algorithm>
#include <array>
#include <cmath>
#include <limits>

using namespace JPH;
static_assert(sizeof(Real) == sizeof(double), "Jolt DOUBLE_PRECISION gerekli");

namespace {
constexpr unsigned capacity = 1025;
constexpr ObjectLayer fixed = 0, moving = 1;

struct Layers {
    BroadPhaseLayerInterfaceTable broad{2, 2};
    ObjectLayerPairFilterTable pairs{2};

    Layers() {
        broad.MapObjectToBroadPhaseLayer(fixed, BroadPhaseLayer(0));
        broad.MapObjectToBroadPhaseLayer(moving, BroadPhaseLayer(1));
        pairs.EnableCollision(fixed, moving);
        pairs.EnableCollision(moving, moving);
    }
};

struct World {
    // Filtre hazırlanırken katman eşlemesi tamamlanmış olmalı.
    Layers layers;
    ObjectVsBroadPhaseLayerFilterTable filter{layers.broad, 2, layers.pairs, 2};
    JobSystemSingleThreaded jobs{cMaxPhysicsJobs};
    TempAllocatorImplWithMallocFallback scratch{16 * 1024 * 1024};
    PhysicsSystem physics;
    // Tüm gövdeler PhysicsSystem ile birlikte silinir. Okuma adımlar arasındadır.
    std::array<const Body *, capacity> bodies{};
    unsigned count = 0;
    bool allow_sleep;

    World(bool sleep, int profile) : allow_sleep(sleep) {
        physics.Init(capacity, 1, 16384, 16384, layers.broad, filter, layers.pairs);
        physics.SetGravity(Vec3(0, -9.81f, 0));
        if (profile >= 1) {
            auto settings = physics.GetPhysicsSettings();
            settings.mPenetrationSlop = 0.001f;
            if (profile == 2) {
                settings.mNumVelocitySteps *= 2;
                settings.mNumPositionSteps *= 2;
            }
            physics.SetPhysicsSettings(settings);
        }
    }
};

bool positive_float(double x) {
    return x <= std::numeric_limits<float>::max() && x > 0 && static_cast<float>(x) > 0;
}
} // namespace

extern "C" {
void jolt_init() {
    RegisterDefaultAllocator();
    Factory::sInstance = new Factory;
    RegisterTypes();
}

void jolt_shutdown() {
    UnregisterTypes();
    delete Factory::sInstance;
    Factory::sInstance = nullptr;
}

void *jolt_create(bool allow_sleep, int profile) {
    return new World(allow_sleep, profile);
}

void jolt_destroy(void *ptr) {
    delete static_cast<World *>(ptr);
}

bool jolt_add(void *ptr, int kind, double x, double y, double z, double hx, double hy, double hz) {
    auto *world = static_cast<World *>(ptr);
    if (!world || world->count >= capacity || kind < 0 || kind > 2 ||
        !std::isfinite(x) || !std::isfinite(y) || !std::isfinite(z) ||
        !positive_float(hx) || (kind != 2 && (!positive_float(hy) || !positive_float(hz))))
        return false;

    Ref<ConvexShape> shape;
    if (kind == 2)
        shape = new SphereShape(float(hx));
    else
        shape = new BoxShape(Vec3(float(hx), float(hy), float(hz)), 0.0f);
    shape->SetDensity(1.0f);
    const bool dynamic = kind != 0;
    BodyCreationSettings body(shape, RVec3(x, y, z), Quat::sIdentity(),
                              dynamic ? EMotionType::Dynamic : EMotionType::Static,
                              dynamic ? moving : fixed);
    body.mAllowSleeping = world->allow_sleep;
    body.mMotionQuality = EMotionQuality::Discrete;
    body.mFriction = 0.6f;
    body.mRestitution = body.mLinearDamping = body.mAngularDamping = 0;
    auto &api = world->physics.GetBodyInterface();
    const Body *created = api.CreateBody(body);
    if (!created)
        return false;
    api.AddBody(created->GetID(), dynamic ? EActivation::Activate : EActivation::DontActivate);
    world->bodies[world->count++] = created;
    return true;
}

bool jolt_step(void *ptr, double dt) {
    auto *world = static_cast<World *>(ptr);
    return world && positive_float(dt) &&
           world->physics.Update(float(dt), 1, &world->scratch, &world->jobs) == EPhysicsUpdateError::None;
}

void jolt_read(void *ptr, unsigned int i, double *out) {
    const auto *world = static_cast<const World *>(ptr);
    if (!out)
        return;
    if (!world || i >= world->count) {
        std::fill_n(out, 14, std::numeric_limits<double>::quiet_NaN());
        return;
    }
    const Body &body = *world->bodies[i];
    const RVec3 p = body.GetPosition();
    const Quat q = body.GetRotation();
    const Vec3 v = body.GetLinearVelocity(), w = body.GetAngularVelocity();
    const double state[] = {
        p.GetX(), p.GetY(), p.GetZ(), q.GetX(), q.GetY(), q.GetZ(), q.GetW(),
        v.GetX(), v.GetY(), v.GetZ(), w.GetX(), w.GetY(), w.GetZ(),
        !body.IsStatic() && !body.IsActive() ? 1.0 : 0.0,
    };
    std::copy_n(state, 14, out);
}
} // extern "C"
