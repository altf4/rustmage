use super::*;

const ENLIST: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnlistBonus,
        targets: TargetPlan::NONE,
        program: &[Instruction::ResolveEnlistBonus],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockTaxWhileAttacking(1)],
    }],
    ..opener(100, 4)
};
const TAX: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..opener(2, 2)
};
const ORDINARY: CardRules = opener(2, 2);

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .other(&[STARTER, "Hill Giant", "Goblin Piker"])
        .rules("Grizzly Bears", &ENLIST)
        .rules("Bear Cub", &ORDINARY)
        .rules("Hill Giant", &TAX)
        .rules("Goblin Piker", &ORDINARY)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let attacker = t.id("Grizzly Bears");
    t.act(Action::Attack { card: attacker });
    t.act(Action::FinishAttackers);
    t.pick(|a| {
        matches!(
            a,
            Action::ChooseEnlist {
                contributor: Some(_)
            }
        )
    });
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.pick(|a| matches!(a, Action::PayAttackCost { .. }));
    t.until(K::Blockers);
    for name in ["Hill Giant", "Goblin Piker"] {
        t.act(Action::Block {
            blocker: t.id(name),
            attacker,
        });
    }
    t.act(Action::FinishBlockers);
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.pick(|a| matches!(a, Action::PayBlockCost { .. }));
    t.until(K::Damage);
    let range = t.game().damage_assignment_range().unwrap();
    let assign = |amount| Action::AssignDamage {
        target: range.target,
        amount,
    };
    t.raw(assign(51), assign(range.maximum + 1));
    t.first(K::Damage);
    drop(t);

    let mut t = Deal::new(&["New Way Forward"]).start(audit);
    t.resolve("New Way Forward");
    t.first(K::DamageSource);
    drop(t);

    const UNTAP: CardRules = CardRules {
        entry: EntryTapped::Always,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
        }],
        ..ORDINARY
    };
    const DRAW: CardRules = spell(&[Instruction::Draw(PlayerSet::Controller, 4)]);
    let mut t = Deal::new(&["Opt", "Grizzly Bears"])
        .rules("Opt", &DRAW)
        .rules("Grizzly Bears", &UNTAP)
        .begin(audit);
    t.until(K::UntapStepChoice);
    t.act(Action::ChooseOptional { accept: true });
    t.open();
    t.mana();
    t.resolve("Opt");
    t.until(K::Discard);
    t.first(K::Discard);
}
