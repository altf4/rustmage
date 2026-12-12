//! The colored hand-exile cost reduces generic mana independently of the declared spell X.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Creature,
            amount: AmountValue::ChosenX,
            maximum: None,
        })),
        &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::Red),
            filter: SacrificeFilter {
                kinds: 0,
                nonland: false,
                other: false,
                source_only: false,
                tokens: None,
                subtype: None,
                keywords: Keywords::NONE,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[(Card::from_name("Torch the Witness").unwrap(), &MARCH)])
}

fn select_clause(g: &mut Game, wanted: CastCostClause) {
    let index = g
        .observe(g.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == wanted && !row.paid)
        .unwrap();
    act(
        g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

fn select_hand(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}

#[test]
fn colored_hand_exiles_extend_spell_x_and_overpayment_never_changes_chosen_x() {
    let _rules = fixture();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Torch the Witness", Zone::Hand);
        let red = put(&mut game, player, "Hill Giant", Zone::Hand);
        let multicolor = put(&mut game, player, "Lightning Helix", Zone::Hand);
        let wrong_color = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Hand);
        let target = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let announce = Action::AnnounceCast { card: spell };
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut game, announce.clone()); // Exiling a red card cannot pay {R}.
        game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
        act(&mut game, announce);
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 2,
                maximum: 4
            }]
        );
        reject(&mut game, Action::ChooseX { value: 1 });
        reject(&mut game, Action::ChooseX { value: 5 });
        let mut maximum = game.clone();
        act(&mut maximum, Action::ChooseX { value: 4 });
        assert_eq!(
            maximum.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 2,
                maximum: 2
            }]
        );
        act(&mut maximum, Action::ChooseX { value: 2 });
        act(
            &mut maximum,
            Action::ChooseTarget {
                target: Target::Card(large),
            },
        );
        act(&mut game, Action::ChooseX { value: 2 });
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 1,
                maximum: 2
            }]
        );
        reject(&mut game, Action::ChooseX { value: 0 });
        reject(&mut game, Action::ChooseX { value: 3 });
        act(&mut game, Action::ChooseX { value: 2 });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(large),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let cost = game.state.announcing.as_ref().unwrap().total_cost.unwrap();
        assert_eq!((cost.generic, cost.colored), (0, [0, 0, 0, 1, 0, 0]));
        let before_payment = game.snapshot();
        for mana_first in [false, true] {
            game.restore(&before_payment).unwrap();
            act(&mut game, Action::BeginOrderedCosts);
            if mana_first {
                select_clause(&mut game, CastCostClause::Mana);
                pay(&mut game);
            }
            select_clause(&mut game, CastCostClause::Additional);
            for invalid in [wrong_color, enemy, spell, target, large] {
                let action = select_hand(&game, invalid);
                reject(&mut game, action);
            }
            let first = select_hand(&game, red);
            let second = select_hand(&game, multicolor);
            let checkpoint = game.snapshot();
            let revision = game.revision();
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == first)
                .unwrap();
            let mut sibling = game.clone();
            let mut different_choice = game.clone();
            act(&mut game, first.clone());
            sibling.apply_index(player, revision, index).unwrap();
            assert_eq!(game.snapshot(), sibling.snapshot());
            sibling.restore(&checkpoint).unwrap();
            assert_eq!(
                sibling.apply_index(player, revision, index),
                Err(Error::StaleRevision)
            );
            act(&mut different_choice, second.clone());
            assert_eq!(
                serde_json::to_value(game.observe(player.other())).unwrap(),
                serde_json::to_value(different_choice.observe(player.other())).unwrap()
            );
            assert!(game.observe(player.other()).cast_costs.is_none());
            assert_eq!(game.object_view(red).zone, Zone::Hand);
            assert_eq!(game.object_view(multicolor).zone, Zone::Hand);
            reject(&mut game, first);
            act(&mut game, second);
            if !mana_first {
                select_clause(&mut game, CastCostClause::Mana);
                pay(&mut game);
            }
            let item = game.state.stack.last().expect("paid spell");
            assert_eq!(item.x, Some(2));
            let paid = item.paid_additional_cost.as_ref().unwrap();
            assert_eq!((paid.selected, paid.count), (2, 2));
            assert_eq!(game.object_view(red).zone, Zone::Exile);
            assert_eq!(game.object_view(multicolor).zone, Zone::Exile);
            assert_eq!(game.object_view(wrong_color).zone, Zone::Hand);
            assert_eq!(game.object_view(enemy).zone, Zone::Hand);
            let life = game.state.players[player.index()].life;
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].life, life + 2);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        }
    }
}

#[test]
fn declaring_zero_exiles_leaves_an_eligible_hand_card_private() {
    let _rules = fixture();
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    let spell = put(&mut game, player, "Torch the Witness", Zone::Hand);
    let red = put(&mut game, player, "Hill Giant", Zone::Hand);
    let target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 1
        }]
    );
    act(&mut game, Action::ChooseX { value: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    let item = game.state.stack.last().unwrap();
    assert_eq!(item.x, Some(2));
    assert!(item.paid_additional_cost.is_none());
    assert_eq!(game.object_view(red).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn a_hand_discount_cannot_pay_a_target_specific_life_fee_or_hide_an_affordable_larger_target() {
    const TAX: &[StaticAbilityGroup] = &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellsTargetingSourceLifeCost(3)],
    }];
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: TAX,
        extras: &CardExtras {
            static_ability_groups: TAX,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Torch the Witness").unwrap(), &MARCH),
        (Card::GrizzlyBears, &PROVIDER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Torch the Witness", Zone::Hand);
    put(&mut g, p, "Hill Giant", Zone::Hand);
    let protected = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.players[p.index()].life = 2;
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    let start = Action::AnnounceCast { card: spell };
    reject(&mut g, start.clone());
    let large = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, start);
    assert_eq!(
        g.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 4,
            maximum: 4
        }]
    );
    reject(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, Action::ChooseX { value: 4 });
    reject(&mut g, Action::ChooseX { value: 0 });
    act(&mut g, Action::ChooseX { value: 1 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
}
