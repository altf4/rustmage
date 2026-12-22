//! Exact mana contributor choices and completed once-per-turn mana activations.

use crate::support::*;
use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

const MANA: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::any_color(1))],
};
const RELIC: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..MANA
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::TapPermanents(1),
                        any: &[CostMatch::Legendary],
                    },
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            ..MANA
        },
    ],
    ..CardRules::EMPTY
};

fn select_contributor(game: &mut Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn finish_mana(game: &mut Game, production: Mana) {
    pay(game);
    if matches!(game.state.pending, Pending::EffectMana { .. }) {
        act(game, Action::ChooseMana { production });
    }
}

#[test]
fn an_exact_legendary_contributor_must_tap_before_the_spell() {
    let template = Card::from_name("Springleaf Drum").unwrap();
    let _rules = fixture_rules::activate(&[(template, &RELIC)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let relic = spawn(&mut game, player, template, Zone::Battlefield);
        let ordinary = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let legendary = put(
            &mut game,
            player,
            "Kellan, Planar Trailblazer",
            Zone::Battlefield,
        );
        let tapped = put(
            &mut game,
            player,
            "Kutzil, Malamet Exemplar",
            Zone::Battlefield,
        );
        let opponent = put(
            &mut game,
            player.other(),
            "Kellan, Planar Trailblazer",
            Zone::Battlefield,
        );
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        game.state.objects[relic as usize].tapped = true;
        game.state.objects[legendary as usize].summoning_sick = true;
        game.state.objects[tapped as usize].tapped = true;
        game.state.players[player.index()].mana = [0; 6];

        let mut blocked = game.clone();
        blocked.state.objects[legendary as usize].tapped = true;
        reject(&mut blocked, Action::AnnounceCast { card: spell });

        reject(&mut game, Action::AnnounceCast { card: spell });
        act(
            &mut game,
            Action::AnnounceMana {
                card: relic,
                ability: 1,
                counter_payment: Counters::default(),
                production: RED,
            },
        );
        for missing in [ordinary, tapped, opponent] {
            let choice = select_contributor(&mut game, missing);
            reject(&mut game, choice);
        }
        let action = select_contributor(&mut game, legendary);
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&saved).unwrap();

        finish_mana(&mut game, RED);
        assert!(game.object_view(legendary).tapped);
        assert!(!game.object_view(ordinary).tapped);
        assert_eq!(game.state.players[player.index()].mana, RED);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 18);
    }
}

#[test]
fn a_live_legendary_creature_source_can_itself_pay_the_contributor_cost() {
    const LEGENDARY_CREATURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        ..RELIC
    };
    let legendary = Card::from_name("Kellan, Planar Trailblazer").unwrap();
    let _rules = fixture_rules::activate(&[(legendary, &LEGENDARY_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, legendary, Zone::Battlefield);
    game.state.objects[source as usize].summoning_sick = true;
    game.state.players[player.index()].mana = [0; 6];

    let cost = |ability| Action::AnnounceMana {
        card: source,
        ability,
        counter_payment: Counters::default(),
        production: RED,
    };
    reject(&mut game, cost(0));
    act(&mut game, cost(1));
    let choice = select_contributor(&mut game, source);
    act(&mut game, choice);
    finish_mana(&mut game, RED);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[player.index()].mana, RED);
}

#[test]
fn an_existing_once_each_turn_mana_activation_limits_projected_and_real_payments() {
    let player = Player::P0;
    let mut game = scenario(player);
    let guide = put(&mut game, player, "Scarecrow Guide", Zone::Battlefield);
    let archdruid = put(&mut game, player, "Elvish Archdruid", Zone::Hand);
    game.state.objects[guide as usize].summoning_sick = true;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];

    let cast = Action::AnnounceCast { card: archdruid };
    reject(&mut game, cast.clone());
    let second = put(&mut game, player, "Scarecrow Guide", Zone::Battlefield);
    reject(&mut game, cast.clone());
    let convert = |card| Action::ActivateMana {
        card,
        ability: 0,
        payment: COLORLESS,
        counter_payment: Counters::default(),
        production: GREEN,
    };
    act(&mut game, convert(guide));
    reject(&mut game, convert(guide));
    reject(&mut game, cast.clone());
    act(&mut game, convert(second));
    act(&mut game, cast);
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(archdruid));
    assert!(!game.object_view(guide).tapped);

    game.state.players[player.index()].mana = COLORLESS;
    reject(&mut game, convert(guide));
    game.begin_turn();
    game.state.players[player.index()].mana = COLORLESS;
    act(&mut game, convert(guide));
    assert_eq!(game.state.players[player.index()].mana, GREEN);
}
