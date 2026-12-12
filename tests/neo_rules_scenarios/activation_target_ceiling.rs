//! A target mana-value ceiling can make an activation legal only above zero.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RECOVER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter {
                    kinds: 2,
                    keywords: Keywords::NONE,
                    source_only: false,
                    other: false,
                    nonland: false,
                    subtype: None,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 16 | 32,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        program: &[Instruction::ActivationX, Instruction::ReturnToBattlefield],
    }],
    ..CardRules::EMPTY
};

#[test]
fn funded_x_starts_at_the_cheapest_own_target_and_requires_returning_a_land() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECOVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let begin = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let target = |card| Action::ChooseTarget {
            target: Target::Card(card),
        };
        let enemy = put(
            &mut game,
            player.other(),
            "Swiftfoot Boots",
            Zone::Graveyard,
        );
        let wrong = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let land = put(&mut game, player, "Plains", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
        reject(&mut game, begin.clone());
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Graveyard);
        let mut missing_cost = game.clone();
        missing_cost.move_object(land, Zone::Hand);
        reject(&mut missing_cost, begin.clone());
        let mut short = game.clone();
        short.state.players[player.index()].mana[5] = 1;
        reject(&mut short, begin.clone());
        let mut more = game.clone();
        more.state.players[player.index()].mana[5] = 4;
        act(&mut more, begin.clone());
        assert_eq!(
            more.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 2,
                maximum: 4
            }]
        );
        act(&mut more, Action::ChooseX { value: 4 });
        assert!(more.legal_actions().contains(&target(boots)));

        act(&mut game, begin);
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 2,
                maximum: 2
            }]
        );
        for x in [0, 1, 3] {
            reject(&mut game, Action::ChooseX { value: x });
        }
        let saved = game.snapshot();
        let select = Action::ChooseX { value: 2 };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == select)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, target(enemy));
        reject(&mut game, target(wrong));
        act(&mut game, target(boots));
        for _ in 0..10 {
            if game.state.announcing.is_none() {
                break;
            }
            let actions = game.legal_actions();
            if actions.contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            } else if actions.contains(&Action::BeginOrderedCosts) {
                act(&mut game, Action::BeginOrderedCosts);
            } else if let Some(action) = actions
                .iter()
                .find(|a| matches!(a, Action::ChooseCastCost { .. }))
            {
                act(&mut game, action.clone());
            } else if matches!(game.state.pending, Pending::AdditionalCost { .. }) {
                let object = game.object_ref(land);
                act(&mut game, Action::ChooseAdditionalCost { object });
            } else {
                pay(&mut game);
            }
        }
        assert_eq!(game.state.stack.last().unwrap().x, Some(2));
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        let mut stale = game.clone();
        stale.move_object(boots, Zone::Exile);
        stale.move_object(boots, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(boots).zone, Zone::Graveyard);
        settle(&mut game);
        assert!(game.on_battlefield(boots));
        game.restore(&saved).unwrap();
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert_eq!(game.object_view(boots).zone, Zone::Graveyard);
    }
}
