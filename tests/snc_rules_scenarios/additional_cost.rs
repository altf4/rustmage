use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const THREE_WAY_COST: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeDiscardOrLife(4),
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
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_clause(game: &mut Game, clause: CastCostClause) {
    let index = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index.try_into().unwrap(),
        },
    );
}

#[test]
fn choose_exactly_one_of_sacrifice_discard_or_life_in_either_cost_order() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &THREE_WAY_COST)]);
    for player in [Player::P0, Player::P1] {
        let mut source = scenario(player);
        let spell = put(&mut source, player, "Hill Giant", Zone::Hand);
        let creature = put(&mut source, player, "Bear Cub", Zone::Battlefield);
        let land = put(&mut source, player, "Forest", Zone::Battlefield);
        let discard = put(&mut source, player, "Forest", Zone::Hand);
        let rival_creature = put(&mut source, player.other(), "Bear Cub", Zone::Battlefield);
        let rival_hand = put(&mut source, player.other(), "Forest", Zone::Hand);

        for mana_first in [false, true] {
            let mut game = source.clone();
            act(&mut game, Action::AnnounceCast { card: spell });
            act(&mut game, Action::BeginOrderedCosts);
            if mana_first {
                choose_clause(&mut game, CastCostClause::Mana);
                pay(&mut game);
            }
            choose_clause(&mut game, CastCostClause::Additional);
            let view = game.observe(player).additional_cost.unwrap();
            let sacrifice = game.object_ref(creature);
            let hand = game.object_ref(discard);
            assert_eq!(view.kind, EffectChoiceKind::SacrificeDiscardOrLife(4));
            assert_eq!(view.candidates, [sacrifice, hand]);
            assert!(game.observe(player.other()).additional_cost.is_none());

            for invalid in [land, rival_creature, rival_hand, spell] {
                let object = game.object_ref(invalid);
                reject(&mut game, Action::ChooseAdditionalCost { object });
            }

            let before = game.snapshot();
            for (action, cost_object, cost_life) in [
                (
                    Action::ChooseAdditionalCost { object: sacrifice },
                    Some(creature),
                    0,
                ),
                (
                    Action::ChooseAdditionalCost { object: hand },
                    Some(discard),
                    0,
                ),
                (Action::ChooseAdditionalLife, None, 4),
            ] {
                let index = game
                    .legal_actions()
                    .iter()
                    .position(|candidate| *candidate == action)
                    .unwrap();
                let mut indexed = game.clone();
                indexed.apply_index(player, game.revision(), index).unwrap();
                act(&mut game, action);
                assert_eq!(game.snapshot(), indexed.snapshot());
                if !mana_first {
                    choose_clause(&mut game, CastCostClause::Mana);
                    pay(&mut game);
                }
                settle(&mut game);
                assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
                assert_eq!(
                    game.state.players[player.index()].life,
                    STARTING_LIFE - cost_life
                );
                for (object, before) in [(creature, Zone::Battlefield), (discard, Zone::Hand)] {
                    let after = if Some(object) == cost_object {
                        Zone::Graveyard
                    } else {
                        before
                    };
                    assert_eq!(game.object_view(object).zone, after);
                }
                game.restore(&before).unwrap();
            }
        }
    }
}

#[test]
fn mana_alone_cannot_cast_and_a_single_available_nonlife_option_is_sufficient() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &THREE_WAY_COST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].life = 3;
    let spell = put(&mut game, player, "Hill Giant", Zone::Hand);
    put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());

    let mut only_creature = game.clone();
    let creature = put(&mut only_creature, player, "Bear Cub", Zone::Battlefield);
    let hand = put(&mut game, player, "Forest", Zone::Hand);
    for (mut branch, selected) in [(only_creature, creature), (game, hand)] {
        act(&mut branch, announce.clone());
        act(&mut branch, Action::BeginOrderedCosts);
        choose_clause(&mut branch, CastCostClause::Additional);
        reject(&mut branch, Action::ChooseAdditionalLife);
        let object = branch.object_ref(selected);
        assert_eq!(
            branch.observe(player).additional_cost.unwrap().candidates,
            [object]
        );
        act(&mut branch, Action::ChooseAdditionalCost { object });
        choose_clause(&mut branch, CastCostClause::Mana);
        pay(&mut branch);
        assert_eq!(branch.object_view(selected).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[player.index()].life, 3);
    }
}
