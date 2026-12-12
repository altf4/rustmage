//! Subtype qualification uses the sole declared attacker at declaration time.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Entering,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

const GRANT_TYPES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::AddCreatureTypes {
            subject: Subject::Targets,
            types: &["Warrior", "Samurai"],
        }],
    ),
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn subtype_solo_attack_requires_one_declared_creature_and_remembers_its_incarnation() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &OBSERVER),
        (Card::GiantGrowth, &GRANT_TYPES),
    ]);
    let player = Player::P1;
    let mut root = scenario(player);
    put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let attacker = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let companion = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let grant = put(&mut root, player, "Giant Growth", Zone::Hand);
    cast(&mut root, grant, Some(Target::Card(attacker)));
    settle(&mut root);

    for declared in [vec![], vec![companion], vec![attacker, companion]] {
        let mut game = root.clone();
        declare(&mut game, &declared);
        assert!(game.state.stack.is_empty());
        assert!(game.state.pending_triggers.is_empty());
        assert!(game.state.ordering_triggers.is_empty());
    }

    declare(&mut root, &[attacker]);
    let object = root.object_ref(attacker);
    assert_eq!(root.state.stack.len(), 1);
    let trigger = root.state.stack.last().unwrap();
    assert_eq!(trigger.controller, player);
    assert_eq!(trigger.entering_object, Some(object));

    let mut returned = root.clone();
    returned.move_object(attacker, Zone::Hand);
    returned.move_object(attacker, Zone::Battlefield);
    settle(&mut returned);
    assert_ne!(returned.object_ref(attacker), object);
    assert_eq!(returned.counter_count(attacker, CounterKind::PlusOne), 0);

    settle(&mut root);
    assert_eq!(root.counter_count(attacker, CounterKind::PlusOne), 1);
}

#[test]
fn losing_the_only_matching_subtype_after_declaration_keeps_the_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let attacker = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    assert!(game.has_subtype(attacker, "Warrior"));
    assert!(!game.has_subtype(attacker, "Samurai"));
    declare(&mut game, &[attacker]);

    let object = game.object_ref(attacker);
    game.apply_temporary_copy(
        object,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    assert!(!game.has_subtype(attacker, "Warrior"));
    game.move_object(observer, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(attacker, CounterKind::PlusOne), 1);
}
