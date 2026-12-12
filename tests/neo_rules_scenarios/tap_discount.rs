use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TAP_DISCOUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::Damage(10)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::TapForGenericReduction,
            filter: SacrificeFilter {
                kinds: 1,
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
    fixture_rules::activate(&[(Card::from_name("Big Score").unwrap(), &TAP_DISCOUNT)])
}

#[test]
fn tap_discount_accepts_sick_creatures_and_surplus_taps_but_leaves_colored_mana_due() {
    let _fixture = fixture();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Big Score", Zone::Hand);
        let creatures = (0..4)
            .map(|_| {
                let id = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
                game.state.objects[id as usize].summoning_sick = true;
                id
            })
            .collect::<Vec<_>>();
        let tapped = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[tapped as usize].tapped = true;
        let opposing = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;

        let announce = Action::AnnounceCast { card: spell };
        game.state.players[player.index()].mana = [0; 6];
        reject(&mut game, announce.clone());
        game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
        act(&mut game, announce);
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 3,
                maximum: 4
            }]
        );
        let declared = game.snapshot();
        for count in [3, 4] {
            game.restore(&declared).unwrap();
            act(&mut game, Action::ChooseX { value: count });
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(player.other()),
                },
            );
            act(&mut game, Action::BeginOrderedCosts);
            let additional = game
                .observe(player)
                .cast_costs
                .unwrap()
                .clauses
                .iter()
                .position(|row| row.clause == CastCostClause::Additional)
                .unwrap();
            act(
                &mut game,
                Action::ChooseCastCost {
                    clause: additional as u16,
                },
            );
            for id in [tapped, opposing, land] {
                let action = Action::ChooseAdditionalCost {
                    object: game.object_ref(id),
                };
                reject(&mut game, action);
            }
            let first = Action::ChooseAdditionalCost {
                object: game.object_ref(creatures[0]),
            };
            let checkpoint = game.snapshot();
            let revision = game.revision();
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == first)
                .unwrap();
            let mut sibling = game.clone();
            act(&mut game, first.clone());
            sibling.apply_index(player, revision, index).unwrap();
            assert_eq!(game.snapshot(), sibling.snapshot());
            sibling.restore(&checkpoint).unwrap();
            assert_eq!(
                sibling.apply_index(player, revision, index),
                Err(Error::StaleRevision)
            );
            reject(&mut game, first);
            for &id in &creatures[1..count as usize] {
                let action = Action::ChooseAdditionalCost {
                    object: game.object_ref(id),
                };
                act(&mut game, action);
            }
            let mana = game
                .observe(player)
                .cast_costs
                .unwrap()
                .clauses
                .iter()
                .position(|row| row.clause == CastCostClause::Mana)
                .unwrap();
            act(
                &mut game,
                Action::ChooseCastCost {
                    clause: mana as u16,
                },
            );
            pay(&mut game);
            assert_eq!(
                game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
                1
            );
            for (index, id) in creatures.iter().enumerate() {
                assert_eq!(game.object_view(*id).tapped, index < count as usize);
            }
            assert!(!game.object_view(opposing).tapped);
            let life = game.state.players[player.other().index()].life;
            settle(&mut game);
            assert_eq!(game.state.players[player.other().index()].life, life - 10);
        }
    }
}

#[test]
fn a_mana_creature_cannot_fund_mana_and_the_tap_discount_together() {
    let _fixture = fixture();
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Big Score", Zone::Hand);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut game, announce.clone());
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut game, announce);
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
            target: Target::Player(player.other()),
        },
    );
    act(&mut game, Action::TapMana { card: elf });
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
        4
    );
}
