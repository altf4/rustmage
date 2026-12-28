//! Recipient-owned activations retain their source and controller after the grant expires.
use super::*;

#[test]
fn aer_granted_activation_replays_a_receivers_target_before_the_donor_leaves() {
    const GRANT: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        extras: &CardExtras {
            self_granted_activation_templates: &[0],
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::GrantTargetActivationWhileSourceControlled(0)],
        }],
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[Instruction::Damage(2)],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        }],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Elvish Visionary", "Short Bow", "Unsummon"])
        .rules("Elvish Visionary", &GRANT)
        .start(&mut audit);
    trial.resolve("Short Bow");
    trial.resolve("Elvish Visionary");
    trial.target_card("Short Bow");
    trial.pass();
    let donor = trial.id("Elvish Visionary");
    let artifact = trial.id("Short Bow");
    let source = trial.game().object_ref(artifact);
    trial.pick(|action| matches!(action, Action::AnnounceSelfGrantedAbility { source: object, .. } if *object == source));
    assert_eq!(trial.kind(), K::Targets);
    trial.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    trial.finish_payment();
    trial.cast("Unsummon", Some(Target::Card(donor)));
    trial.pass();
    assert!(trial.game().observe(P0).self_granted_abilities.is_none());
    trial.pass();
    assert_eq!(trial.game().state.players[P1.index()].life, 18);
    assert!(trial.game().object_view(artifact).tapped);
    drop(trial);
    audit.check(&[K::Targets]);
}
