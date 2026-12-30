use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const FOREST_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledLandSubtypeTapManaBonus {
            land_type: BasicLandType::Forest,
            mana: [0, 0, 0, 0, 1, 0],
        }],
    }],
    ..CardRules::EMPTY
};
const SACRIFICED_FOREST: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 1, 0, 0,
        ]))],
        targets: TargetPlan::NONE,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        cycling: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_forest_mana_bonus_applies_to_effective_nonbasic_types_and_sacrificed_sources() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let dual = Card::from_name("Tangled Islet").unwrap();
    let _rules =
        fixture_rules::activate(&[(provider, &FOREST_MANA), (Card::Forest, &SACRIFICED_FOREST)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        spawn(&mut game, player.other(), provider, Zone::Battlefield);
        let mountain = spawn(&mut game, player, Card::Mountain, Zone::Battlefield);
        let islet = spawn(&mut game, player, dual, Zone::Battlefield);
        let forest = spawn(&mut game, player, Card::Forest, Zone::Battlefield);
        game.state.players[player.index()].mana = [0; 6];
        act(&mut game, Action::TapMana { card: mountain });
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 1, 0, 0]);
        act(&mut game, Action::TapMana { card: islet });
        assert_eq!(game.state.players[player.index()].mana, [0, 1, 0, 1, 1, 0]);
        let red = [0, 0, 0, 1, 0, 0];
        choose(&mut game, |action| {
            matches!(action,
            Action::ActivateMana { card, production, .. }
                | Action::AnnounceMana { card, production, .. } if *card == forest && *production == red)
        });
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(forest).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].mana, [0, 1, 0, 2, 2, 0]);
    }
}

const JIANG: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledCreaturesWithCounter(Some(CounterKind::PlusOne)),
            ManaProduction::Choice {
                mask: 31,
                amount: 1,
            },
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn live_counter_bearers_grant_the_same_mana_in_funding_and_normal_play() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &JIANG)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, provider, Zone::Battlefield);
        let countered = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let shielded = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let land = spawn(&mut game, player, Card::Forest, Zone::Battlefield);
        let hand = put(&mut game, player, "Bear Cub", Zone::Hand);
        game.add_counter(shielded, CounterKind::Shield, 1);
        game.state.players[player.index()].mana = [0; 6];
        let announce = Action::AnnounceCast { card: hand };
        reject(&mut game, announce.clone());
        game.add_counter(countered, CounterKind::PlusOne, 1);
        assert!(game.legal_actions().contains(&announce));
        let mut removed = game.clone();
        removed.move_object(source, Zone::Graveyard);
        reject(&mut removed, announce);

        let green = [0, 0, 0, 0, 1, 0];
        choose(&mut game, |action| {
            matches!(action,
            Action::TapGrantedMana { card, production, .. }
                | Action::AnnounceGrantedMana { card, production, .. }
                    if *card == countered && *production == green)
        });
        if matches!(game.state.pending, Pending::EffectMana { .. }) {
            choose(
                &mut game,
                |action| matches!(action, Action::ChooseMana { production } if *production == green),
            );
        }
        act(&mut game, Action::TapMana { card: land });
        cast(&mut game, hand, None);
        settle(&mut game);
        assert_eq!(game.object_view(hand).zone, Zone::Battlefield);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}
