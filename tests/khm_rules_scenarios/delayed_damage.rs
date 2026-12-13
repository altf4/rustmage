use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DELAYED_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::CANT_BE_BLOCKED,
            },
            Instruction::DelayTargetEvent {
                event: DelayedTargetEvent::DealsDamage,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
    }],
    ..CardRules::EMPTY
};

#[test]
fn delayed_return_reacts_only_to_positive_damage_from_the_exact_watched_creature() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DELAYED_RETURN)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let watched = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let subject = root.object_ref(watched);
    root.change_controller(subject, player);
    let spell = put(&mut root, player, "Shock", Zone::Hand);
    cast(&mut root, spell, Some(Target::Card(watched)));
    settle(&mut root);
    assert!(
        root.object_view(watched)
            .keywords
            .contains(Keywords::CANT_BE_BLOCKED)
    );
    assert_eq!(root.object_view(spell).zone, Zone::Graveyard);
    let recipient = put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
    let damage = DamageEvent {
        preventable: true,
        source: root.damage_source(watched),
        target: Target::Card(recipient),
        amount: 1,
        combat: false,
    };
    let mut shielded = root.clone();
    shielded.add_counter(recipient, CounterKind::Shield, 1);
    shielded.apply_damage_batch(&[damage]);
    shielded.advance_replacements(false);
    assert!(shielded.state.pending_triggers.is_empty() && shielded.state.stack.is_empty());
    assert_eq!(shielded.object_view(watched).zone, Zone::Battlefield);

    let mut replaced = root.clone();
    replaced.move_object(watched, Zone::Exile);
    replaced.move_object(watched, Zone::Battlefield);
    replaced.apply_damage_batch(&[DamageEvent {
        source: replaced.damage_source(watched),
        ..damage
    }]);
    replaced.advance_replacements(false);
    assert!(replaced.state.pending_triggers.is_empty() && replaced.state.stack.is_empty());

    for combat in [false, true] {
        let mut branch = root.clone();
        branch.apply_damage_batch(&[DamageEvent { combat, ..damage }]);
        branch.advance_replacements(false);
        branch.prepare_triggers();
        assert_eq!(branch.state.stack.len(), 1);
        assert_eq!(branch.state.stack[0].controller, player);
        assert!(branch.state.stack[0].targets.is_empty());
        settle(&mut branch);
        let returned = branch.object_view(watched);
        assert_eq!(returned.zone, Zone::Hand);
        assert_eq!(returned.owner, player.other());
    }
}
