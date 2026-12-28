//! Aether Revolt crew cost alternatives.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const CREW: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    targets: TargetPlan::NONE,
    program: &[Instruction::Crew { minimum: 3 }],
    exhaust: false,
    cycling: false,
    sorcery: false,
    once_per_turn: false,
};

const VEHICLE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[CREW],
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

const CHARGED_VEHICLE: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        ..CREW
    }],
    ..VEHICLE
};

fn crew(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn crew_can_pay_loyalty_without_crewers_or_a_loyalty_activation() {
    let actor = Player::P0;
    let definition = Card::from_name("Irontread Crusher").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &VEHICLE)]);
    let mut game = scenario(actor);
    let vehicle = spawn(&mut game, actor, definition, Zone::Battlefield);
    let walker = put(&mut game, actor, "Gideon of the Trials", Zone::Battlefield);
    let their_walker = put(
        &mut game,
        actor.other(),
        "Gideon of the Trials",
        Zone::Battlefield,
    );
    let fighter = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 2);

    act(&mut game, crew(vehicle));
    let pay_loyalty = Action::ChooseAdditionalCost {
        object: game.object_ref(walker),
    };
    let opposing_loyalty = Action::ChooseAdditionalCost {
        object: game.object_ref(their_walker),
    };
    reject(&mut game, opposing_loyalty);
    let options = game.legal_actions();
    let index = options
        .iter()
        .position(|action| *action == pay_loyalty)
        .unwrap();
    let blocked_payment = game.snapshot();
    let mut indexed = game.clone();
    let mut normal = game.clone();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();

    let starting_loyalty = game.object_view(walker).counters.get(CounterKind::Loyalty);
    act(&mut game, pay_loyalty);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(
        game.object_view(walker).counters.get(CounterKind::Loyalty),
        starting_loyalty - 1
    );
    assert!(!game.object_view(walker).tapped);
    assert!(!game.object_view(fighter).tapped);
    assert_eq!(game.state.stack[0].crew.as_ref().unwrap().contributors, []);
    settle(&mut game);
    assert_eq!(game.stats(vehicle).power, 4);
    assert!(game.legal_actions().contains(&Action::AnnounceActivate {
        card: walker,
        ability: 0,
        counter_payment: Counters::default(),
    }));

    let crewer = normal.object_ref(fighter);
    act(&mut normal, Action::ChooseCrewer { object: crewer });
    act(&mut normal, Action::FinishCrew);
    assert!(normal.object_view(fighter).tapped);
    assert_eq!(
        normal
            .object_view(walker)
            .counters
            .get(CounterKind::Loyalty),
        starting_loyalty
    );
    assert_eq!(
        normal.state.stack[0].crew.as_ref().unwrap().contributors,
        [crewer]
    );
    indexed.restore(&blocked_payment).unwrap();
    assert_eq!(indexed.legal_actions(), options);
}

#[test]
fn a_separate_generic_cost_defers_the_loyalty_debit_until_payment() {
    let actor = Player::P1;
    let definition = Card::from_name("Irontread Crusher").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &CHARGED_VEHICLE)]);
    let mut game = scenario(actor);
    let vehicle = spawn(&mut game, actor, definition, Zone::Battlefield);
    let walker = put(&mut game, actor, "Gideon of the Trials", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 1);
    let before = game.object_view(walker).counters.get(CounterKind::Loyalty);
    act(&mut game, crew(vehicle));
    let walker_reference = game.object_ref(walker);
    act(
        &mut game,
        Action::ChooseAdditionalCost {
            object: walker_reference,
        },
    );
    assert!(matches!(game.state.pending, Pending::PayCosts { player } if player == actor));
    assert_eq!(
        game.object_view(walker).counters.get(CounterKind::Loyalty),
        before
    );
    pay(&mut game);
    assert_eq!(
        game.object_view(walker).counters.get(CounterKind::Loyalty),
        before - 1
    );
    assert_eq!(
        game.state.stack[0].crew.as_ref().unwrap().paid_power,
        Some(0)
    );
    settle(&mut game);
    assert!(game.object_view(vehicle).kinds & 1 != 0);
}

#[test]
fn loyalty_crew_menu_funding_work_scales_with_the_board_once() {
    fn menu_cutoff(walkers: usize) -> usize {
        let actor = Player::P0;
        let definition = Card::from_name("Irontread Crusher").unwrap();
        let _fixture = fixture_rules::activate(&[(definition, &VEHICLE)]);
        let mut game = scenario(actor);
        let vehicle = spawn(&mut game, actor, definition, Zone::Battlefield);
        put(&mut game, actor, "Mirror Box", Zone::Battlefield);
        let sources: Vec<_> = (0..walkers)
            .map(|_| {
                let walker = put(&mut game, actor, "Gideon of the Trials", Zone::Battlefield);
                game.add_counter(walker, CounterKind::Loyalty, 1);
                game.object_ref(walker)
            })
            .collect();
        act(&mut game, crew(vehicle));
        let options = game.legal_actions();
        assert_eq!(
            options
                .iter()
                .filter_map(|action| match action {
                    Action::ChooseAdditionalCost { object } => Some(*object),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            sources,
        );
        let last = Action::ChooseAdditionalCost {
            object: *sources.last().unwrap(),
        };
        let (mut low, mut high) = (0, 1 << 24);
        while low < high {
            let next = (low + high) / 2;
            Game::limit_next_legality_check(next);
            if game.legal_action_space().choices.contains(&last) {
                high = next;
            } else {
                low = next + 1;
            }
        }
        low
    }

    let small = menu_cutoff(32);
    let wide = menu_cutoff(96);
    assert!(wide <= small * 4, "crew menu work grew {small} → {wide}");
}
