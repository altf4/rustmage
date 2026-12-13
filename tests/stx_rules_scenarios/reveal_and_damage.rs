use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SNARL: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealEitherSubtype("Island", "Mountain"),
    ..CardRules::EMPTY
};

#[test]
fn either_land_type_may_be_revealed_only_from_the_entering_controllers_hand() {
    let _fixture = fixture_rules::activate(&[(Card::Forest, &SNARL)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let land = put(&mut game, p, "Forest", Zone::Hand);
        let island = put(&mut game, p, "Island", Zone::Hand);
        let dual = put(&mut game, p, "Steam Vents", Zone::Hand);
        let mountain = put(&mut game, p, "Mountain", Zone::Hand);
        let board = put(&mut game, p, "Mountain", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Island", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        for illegal in [land, board, enemy] {
            let object = game.object_ref(illegal);
            reject(
                &mut game,
                Action::ChooseEntryBehold {
                    object: Some(object),
                },
            );
        }
        let before = game.snapshot();
        for selection in [None, Some(island), Some(mountain), Some(dual)] {
            game.restore(&before).unwrap();
            let object = selection.map(|card| game.object_ref(card));
            let mut indexed = game.clone();
            let action = Action::ChooseEntryBehold { object };
            let index = indexed
                .legal_actions()
                .iter()
                .position(|a| a == &action)
                .unwrap();
            indexed.apply_index(p, indexed.revision(), index).unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert_eq!(game.object_view(land).tapped, object.is_none());
            for id in [island, mountain, dual] {
                assert_eq!(
                    game.observe(p.other())
                        .known_hand
                        .contains(&game.object_ref(id)),
                    selection == Some(id)
                );
            }
        }
    }
}

#[test]
fn a_simultaneously_entering_land_can_be_revealed_even_if_the_batch_requires_tapped_entry() {
    let _fixture = fixture_rules::activate(&[(Card::Forest, &SNARL)]);
    for tapped in [true, false] {
        let mut game = scenario(Player::P1);
        let p = game.state.active;
        let first = put(&mut game, p, "Forest", Zone::Hand);
        let second = put(&mut game, p, "Island", Zone::Hand);
        game.stage_entries(
            vec![
                game.entry_move(first, Zone::Battlefield, tapped),
                game.entry_move(second, Zone::Battlefield, false),
            ],
            None,
        );
        game.advance_entries();
        let object = game.object_ref(second);
        act(
            &mut game,
            Action::ChooseEntryBehold {
                object: Some(object),
            },
        );
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(first).tapped, tapped);
        assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    }
}

const WATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::CreatureToController,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::Point,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_combat_damage_tracks_each_dealer_and_recipient_in_one_batch() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &WATCH)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let home = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let away = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let one = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let two = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let hits = [
        (one, p, 2, true),
        (two, p, 3, true),
        (own, p.other(), 1, true),
        (own, p, 1, false),
        (away, p, 1, true),
    ];
    let events = hits.map(|(id, player, amount, combat)| DamageEvent {
        source: game.damage_source(id),
        target: Target::Player(player),
        amount,
        preventable: true,
        combat,
    });
    game.apply_damage_batch(&events);
    game.prepare_triggers();
    for _ in 0..20 {
        if game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.pending == Pending::Priority
        {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    assert_eq!(game.counter_count(home, CounterKind::Point), 2);
    assert_eq!(game.counter_count(away, CounterKind::Point), 1);
}
