use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EMBLEM: Card = Card::from_catalogue_id(5338);
const WATCH: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURE_ENTERS,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::EventPower,
            players: None,
        }],
    }],
    ..CardRules::EMPTY
};
const LIFELINKER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};

#[test]
fn the_exact_entering_creature_deals_its_current_or_last_power_from_an_emblem_trigger() {
    let _fixture = fixture_rules::activate(&[(EMBLEM, &WATCH), (Card::GrizzlyBears, &LIFELINKER)]);
    for seat in [Player::P0, Player::P1] {
        let mut game = scenario(seat);
        game.create_emblem(seat, EMBLEM);
        let enemy = put(&mut game, seat.other(), "Hill Giant", Zone::Hand);
        game.move_object(enemy, Zone::Battlefield);
        assert!(game.state.pending_triggers.is_empty());
        let creature = put(&mut game, seat, "Grizzly Bears", Zone::Hand);
        cast(&mut game, creature, None);
        let target = Action::ChooseTarget {
            target: Target::Player(seat.other()),
        };
        for _ in 0..12 {
            if game.legal_actions().contains(&target) {
                break;
            }
            choose(&mut game, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
        act(&mut game, target);
        game.add_counter(creature, CounterKind::PlusOne, 3);
        let mut departed = game.clone();
        departed.move_object(creature, Zone::Hand);
        let old = departed.object_ref(creature);
        let mut current = game;
        current.add_counter(creature, CounterKind::PlusOne, 1);
        settle(&mut current);
        settle(&mut departed);
        assert_eq!(
            (
                current.state.players[seat.index()].life,
                current.state.players[seat.other().index()].life
            ),
            (26, 14)
        );
        assert_eq!(
            (
                departed.state.players[seat.index()].life,
                departed.state.players[seat.other().index()].life
            ),
            (25, 15)
        );
        assert_eq!(departed.object_ref(creature), old);
        assert_eq!(departed.object_view(creature).zone, Zone::Hand);
    }
}

#[test]
fn book_study_and_refine_counters_round_trip_separately_from_hone() {
    let mut counters = Counters::default();
    for (kind, count) in [
        (CounterKind::Book, 1),
        (CounterKind::Study, 2),
        (CounterKind::Refine, 3),
        (CounterKind::Hone, 4),
    ] {
        counters = counters.with(kind, count);
        assert!(CounterKind::ALL.contains(&kind));
    }
    let restored: Counters =
        serde_json::from_str(&serde_json::to_string(&counters).unwrap()).unwrap();
    assert_eq!(restored, counters);
    assert_eq!(restored.get(CounterKind::Refine), 3);
    assert_eq!(restored.get(CounterKind::Hone), 4);
}
