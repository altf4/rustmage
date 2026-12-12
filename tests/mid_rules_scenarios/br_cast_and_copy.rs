use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};
const CURSE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(PlayerSet::EventPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
const FORK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const ABILITY_FORK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Ability),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};
const TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn copying_a_permanent_spell_is_a_separate_event_even_when_the_copy_spell_was_the_players_first_cast()
 {
    let p = Player::P0;
    let aura = Card::from_name("Grievous Wound").unwrap();
    let fork = Card::from_name("Unsummon").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &CURSE), (fork, &FORK)]);
    let mut g = scenario(p);
    let curse = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, curse, Some(Target::Player(p.other())));
    settle(&mut g);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, creature, None);
    let original = g.state.stack.last().unwrap().id;
    act(&mut g, Action::Pass);
    let copier = spawn(&mut g, p.other(), fork, Zone::Hand);
    cast(&mut g, copier, Some(Target::Stack(original)));
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let top = g.state.stack.last().unwrap();
    assert_eq!(top.event_player, Some(p.other()));
    assert!(
        g.state
            .stack
            .iter()
            .any(|spell| spell.kind == StackKind::Spell && spell.is_copy)
    );
    let mut gone = g.clone();
    gone.move_object(curse, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.state.players[p.other().index()].life, 19);
    settle(&mut g);
    g.state.priority = p.other();
    let bolt = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Player(p)));
    assert_eq!(g.state.stack.last().unwrap().event_player, Some(p.other()));
    settle(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (18, 18)
    );
}
#[test]
fn copying_a_triggered_ability_does_not_count_as_copying_a_spell() {
    let p = Player::P0;
    let aura = Card::from_name("Grievous Wound").unwrap();
    let fork = Card::from_name("Unsummon").unwrap();
    let _rules = fixture_rules::activate(&[
        (aura, &CURSE),
        (fork, &ABILITY_FORK),
        (Card::HillGiant, &TRIGGER),
    ]);
    let mut g = scenario(p);
    let curse = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, curse, Some(Target::Player(p.other())));
    settle(&mut g);
    let host = put(&mut g, p, "Hill Giant", Zone::Hand);
    g.move_object(host, Zone::Battlefield);
    g.prepare_triggers();
    let trigger = g.state.stack.last().unwrap().id;
    act(&mut g, Action::Pass);
    let copier = spawn(&mut g, p.other(), fork, Zone::Hand);
    cast(&mut g, copier, Some(Target::Stack(trigger)));
    settle(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (22, 22)
    );
}
