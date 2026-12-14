use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GOD_COST: Mana = [2, 2, 2, 2, 2, 0];
const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
const TREE: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: GOD_COST,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::Subtype("God"),
                maximum: u64::MAX,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            })],
            ..TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                kinds: 2,
                condition: StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_LANDS,
                    minimum: 6,
                },
                production: ManaProduction::Choice {
                    mask: 31,
                    amount: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
const BOUNCE_LAND: CardRules = CardRules {
    effect: Effect::Spell(one(object(2)), &[Instruction::ReturnToHand]),
    ..CardRules::EMPTY
};
const GOD: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const TAPPED_GOD: CardRules = CardRules {
    entry: EntryTapped::Always,
    ..GOD
};
const SHIFTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CHANGELING,
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn replay(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap_or_else(|| panic!("missing {action:?} in {:?}", game.state.pending));
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}
fn tap_grant(card: CardId, grantor: ObjectRef, production: Mana) -> Action {
    Action::TapGrantedMana {
        card,
        grantor,
        production,
    }
}

#[test]
fn the_sixth_land_adds_independent_colored_mana_without_replacing_printed_abilities() {
    let tree = card("Evolving Wilds");
    let _rules = fixture_rules::activate(&[(tree, &TREE), (card("Opt"), &BOUNCE_LAND)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let first = spawn(&mut game, p, tree, Zone::Battlefield);
    let grantor = game.object_ref(first);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut game, p, "Forest", Zone::Battlefield);
    }
    let sixth = spawn(&mut game, p, tree, Zone::Hand);
    let enemy = put(&mut game, p.other(), "Island", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let announce = Action::AnnounceCast { card: shock };
    let native = Action::ActivateMana {
        card: first,
        ability: 0,
        production: GREEN,
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    assert!(game.legal_actions().contains(&native));
    reject(&mut game, tap_grant(forest, grantor, RED));
    reject(&mut game, announce.clone());
    replay(&mut game, Action::PlayLand { card: sixth });
    assert!(game.object_view(sixth).tapped);
    let second = game.object_ref(sixth);
    let actions = game.legal_actions();
    assert!(actions.contains(&native));
    assert!(actions.contains(&Action::TapMana { card: forest }));
    for provider in [grantor, second] {
        for color in 0..5 {
            let mut mana = [0; 6];
            mana[color] = 1;
            assert!(actions.contains(&tap_grant(forest, provider, mana)));
            assert!(actions.contains(&tap_grant(first, provider, mana)));
        }
        reject(&mut game, tap_grant(enemy, provider, RED));
        reject(&mut game, tap_grant(sixth, provider, RED));
    }
    let mut funded = game.clone();
    replay(&mut funded, announce.clone());
    act(
        &mut funded,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if funded.legal_actions().contains(&Action::FinishTargets) {
        act(&mut funded, Action::FinishTargets);
    }
    replay(&mut funded, tap_grant(forest, second, RED));
    pay(&mut funded);
    settle(&mut funded);
    assert_eq!(funded.state.players[p.other().index()].life, 18);
    act(&mut game, Action::Pass);
    let bounce = put(&mut game, p.other(), "Opt", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(sixth)));
    settle(&mut game);
    reject(&mut game, tap_grant(forest, grantor, RED));
    reject(&mut game, tap_grant(forest, second, RED));
    reject(&mut game, announce);
    assert!(game.legal_actions().contains(&native));
}

#[test]
fn any_number_of_god_cards_are_found_privately_and_only_permanents_enter_together() {
    let tree = card("Evolving Wilds");
    let first = card("Ketramose, the New Dawn");
    let second = card("Hazoret, Godseeker");
    let shifter = card("Mutable Explorer");
    let rules = fixture_rules::activate(&[
        (tree, &TREE),
        (first, &GOD),
        (second, &TAPPED_GOD),
        (shifter, &SHIFTER),
    ]);
    rules.pair_faces(Card::Divination, card("Ares, God of War"));
    let p = Player::P1;
    let mut base = scenario(p);
    let source = spawn(&mut base, p, tree, Zone::Battlefield);
    let a = spawn(&mut base, p, first, Zone::Library);
    let b = spawn(&mut base, p, second, Zone::Library);
    let c = spawn(&mut base, p, shifter, Zone::Library);
    let instant = put(&mut base, p, "Crib Swap", Zone::Library);
    let modal = spawn(&mut base, p, Card::Divination, Zone::Library);
    let saved_instant = base.object_ref(instant);
    let action = Action::AnnounceActivate {
        card: source,
        ability: 1,
        counter_payment: Counters::default(),
    };
    base.state.players[p.index()].mana = [2, 2, 2, 2, 1, 0];
    reject(&mut base, action.clone());
    base.state.players[p.index()].mana = GOD_COST;
    replay(&mut base, action);
    pay(&mut base);
    assert_eq!(base.object_view(source).zone, Zone::Graveyard);
    assert_eq!(base.state.players[p.index()].mana, [0; 6]);
    passes(&mut base);
    assert!(base.observe(p.other()).search_choice.is_none());
    assert_eq!(
        base.observe(p).search_choice.as_ref().unwrap().maximum,
        u64::MAX
    );
    reject(&mut base, Action::ChooseSearch { card: modal });
    let library = base.state.players[p.index()].library.clone();
    for selection in [&[][..], &[a][..], &[instant][..], &[a, b, c, instant][..]] {
        let mut game = base.clone();
        for &card in selection {
            replay(&mut game, Action::ChooseSearch { card });
            reject(&mut game, Action::ChooseSearch { card });
            assert_eq!(game.object_view(card).zone, Zone::Library);
            assert!(game.observe(p.other()).search_choice.is_none());
        }
        let chosen: Vec<_> = selection
            .iter()
            .copied()
            .filter(|&id| id != instant)
            .collect();
        let mut expected: Vec<_> = library
            .iter()
            .copied()
            .filter(|id| !chosen.contains(id))
            .collect();
        let mut rng = game.state.rng;
        rng.shuffle(&mut expected);
        replay(&mut game, Action::FinishSearch);
        assert_eq!(game.state.players[p.index()].library.as_slice(), expected);
        assert_eq!(game.state.rng, rng);
        assert_eq!(game.object_ref(instant), saved_instant);
        assert_eq!(game.object_view(instant).zone, Zone::Library);
        assert_eq!(game.object_view(modal).zone, Zone::Library);
        for &card in &chosen {
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
            assert_eq!(game.object_view(card).tapped, card == b);
        }
        if chosen.len() == 3 {
            assert_eq!(game.state.ordering_triggers.len(), 4);
            while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
            }
            settle(&mut game);
            assert_eq!(game.state.players[p.index()].life, 24);
        } else {
            assert!(game.state.stack.is_empty());
        }
    }
}

#[test]
fn permanent_entry_uses_the_incoming_definition_when_physical_types_are_mixed() {
    let p = Player::P0;
    let mut game = scenario(p);
    let virtue = put(
        &mut game,
        p,
        "Virtue of Persistence // Locthwain Scorn",
        Zone::Graveyard,
    );
    let origins = put(
        &mut game,
        p,
        "Esper Origins // Summon: Esper Maduin",
        Zone::Graveyard,
    );

    let mut direct = game.clone();
    direct.move_object(virtue, Zone::Battlefield);
    direct.move_object(origins, Zone::Battlefield);
    assert_eq!(direct.object_view(virtue).zone, Zone::Battlefield);
    assert_eq!(direct.object_view(origins).zone, Zone::Graveyard);

    game.stage_entries(
        vec![
            game.entry_move(virtue, Zone::Battlefield, false),
            game.entry_move(origins, Zone::Battlefield, false),
        ],
        None,
    );
    assert_eq!(game.object_view(virtue).zone, Zone::Battlefield);
    assert_eq!(game.object_view(origins).zone, Zone::Graveyard);
}
