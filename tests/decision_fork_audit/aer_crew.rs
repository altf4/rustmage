//! Reconstruct both alternate payment routes from an actual Crew announcement.
use super::*;

const VEHICLE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[Instruction::Crew { minimum: 3 }],
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CrewLoyaltyAlternative],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const CREWER: CardRules = opener(4, 4);

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Irontread Crusher", "Gideon of the Trials", "Hill Giant"])
        .rules("Irontread Crusher", &VEHICLE)
        .rules("Hill Giant", &CREWER)
        .start(audit);
    trial.resolve("Irontread Crusher");
    trial.resolve("Gideon of the Trials");
    trial.announce_ability("Irontread Crusher", 0);
    assert_eq!(trial.kind(), K::Crew);
    let walker = trial.id("Gideon of the Trials");
    let loyalty = trial
        .game()
        .object_view(walker)
        .counters
        .get(CounterKind::Loyalty);
    let walker_ref = trial.game().object_ref(walker);
    let fighter = trial.id("Hill Giant");
    let fighter_ref = trial.game().object_ref(fighter);
    assert!(
        trial
            .game()
            .legal_actions()
            .contains(&Action::ChooseCrewer {
                object: fighter_ref
            })
    );
    trial.act(Action::ChooseAdditionalCost { object: walker_ref });
    assert!(!trial.game().object_view(fighter).tapped);
    assert_eq!(
        trial
            .game()
            .object_view(walker)
            .counters
            .get(CounterKind::Loyalty),
        loyalty - 1
    );
    trial.pass();
    assert!(
        trial
            .game()
            .object_view(trial.id("Irontread Crusher"))
            .kinds
            & 1
            != 0
    );
}

const MANA_VEHICLE: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        ..VEHICLE.activated[0]
    }],
    ..VEHICLE
};

pub(super) fn exercise_mana(audit: &mut Audit) {
    let mut trial = Deal::new(&["Irontread Crusher", "Gideon of the Trials"])
        .rules("Irontread Crusher", &MANA_VEHICLE)
        .start(audit);
    trial.resolve("Irontread Crusher");
    trial.resolve("Gideon of the Trials");
    trial.announce_ability("Irontread Crusher", 0);
    assert_eq!(trial.kind(), K::Crew);
    let walker = trial.id("Gideon of the Trials");
    let walker_ref = trial.game().object_ref(walker);
    let loyalty = trial
        .game()
        .object_view(walker)
        .counters
        .get(CounterKind::Loyalty);
    trial.act(Action::ChooseAdditionalCost { object: walker_ref });
    assert_eq!(trial.kind(), K::PayCosts);
    assert_eq!(
        trial
            .game()
            .object_view(walker)
            .counters
            .get(CounterKind::Loyalty),
        loyalty
    );
    trial.pay();
    assert_eq!(
        trial
            .game()
            .object_view(walker)
            .counters
            .get(CounterKind::Loyalty),
        loyalty - 1
    );
    trial.pass();
    let vehicle = trial.id("Irontread Crusher");
    assert_ne!(trial.game().object_view(vehicle).kinds & 1, 0);
}
