//! Blockers may impose a minimum on the attacker's current power.
use crate::{forks::branch, passes, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RESTRICTED: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBlockAttackersWithPowerAtMost(
            2,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_blocker_checks_the_attackers_power_only_at_declaration() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RESTRICTED)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let blocker = spawn(&mut game, q, Card::GrizzlyBears, Zone::Battlefield);
    let ordinary = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let negative = put(&mut game, p, "Aegis Turtle", Zone::Battlefield);
    game.state.objects[negative as usize].growth.power = -1;
    let zero = put(&mut game, p, "Aegis Turtle", Zone::Battlefield);
    let two = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let three = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let shrink = put(&mut game, p, "Wring Flesh", Zone::Hand);
    let swamp = put(&mut game, p, "Swamp", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [negative, zero, two, three] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    let block = |attacker| Action::Block { blocker, attacker };
    let menu = game.observe(q).actions;
    assert!(game.observe(p).actions.is_empty());
    for attacker in [negative, zero, two] {
        assert!(!menu.contains(&block(attacker)));
        assert!(menu.contains(&Action::Block {
            blocker: ordinary,
            attacker
        }));
        reject(&mut game, block(attacker));
    }
    assert!(menu.contains(&block(three)));
    let mut changed = game.clone();
    changed.add_counter(two, CounterKind::PlusOne, 1);
    changed.add_counter(three, CounterKind::MinusOne, 1);
    reject(&mut changed, block(three));
    branch(&mut changed, block(two));

    let mut blank = game.clone();
    let source = blank.object_ref(blocker);
    blank.remove_abilities_exact(&[source], source, q, AnimationDuration::Permanent);
    branch(&mut blank, block(two));

    branch(&mut game, block(three));
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.actor(), Some(p));
    act(&mut game, Action::TapMana { card: swamp });
    cast(&mut game, shrink, Some(Target::Card(three)));
    settle(&mut game);
    assert_eq!(stats(&game, three), (0, 2));
    assert!(game.state.blocking.contains(&blocker));
    passes(&mut game);
    assert_eq!(game.object_view(three).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).damage, 0);
    assert_eq!(game.state.players[q.index()].life, 18);
}
