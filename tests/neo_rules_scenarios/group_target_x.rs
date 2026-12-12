//! Spinning Wheel Kick leaves one group fixed and binds its other group to X.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const KICK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1 | 64,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: usize::MAX,
            },
        ]),
        &[
            Instruction::TargetGroupExactlyX(1),
            Instruction::CreaturePowerDamageBatch {
                source: 0,
                recipients: CreaturePowerDamageRecipients::TargetGroup(1),
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn independent_source_and_exact_x_targets_allow_cross_group_duplicates() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &KICK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let dealer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 6];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    let checkpoint = game.snapshot();
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    reject(&mut zero, Action::FinishTargets);
    act(&mut zero, choose(dealer));
    pay(&mut zero);
    assert_eq!(zero.state.stack.last().unwrap().targets.len(), 1);
    settle(&mut zero);
    assert_eq!(zero.object_view(dealer).damage, 0);
    act(&mut game, Action::ChooseX { value: 2 });
    reject(&mut game, choose(victim));
    act(&mut game, choose(dealer));
    reject(&mut game, Action::FinishTargets);
    act(&mut game, choose(victim));
    reject(&mut game, choose(victim));
    reject(&mut game, Action::FinishTargets);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose(dealer))
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choose(dealer));
    assert_eq!(indexed.snapshot(), game.snapshot());
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 0, 2]);
    let mut stale = game.clone();
    stale.move_object(dealer, Zone::Hand);
    stale.move_object(dealer, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(victim).damage, 0);
    let mut partial = game.clone();
    partial.move_object(victim, Zone::Exile);
    settle(&mut partial);
    assert_eq!(partial.object_view(dealer).zone, Zone::Graveyard);
    game.add_counter(dealer, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dealer).zone, Zone::Graveyard);
    game.restore(&checkpoint).unwrap();
    assert_eq!(game.x_choice().unwrap().intervals[0].maximum, 2);
}
