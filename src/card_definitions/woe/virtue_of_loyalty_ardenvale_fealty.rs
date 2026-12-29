// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
        ],
    }],
    extras: &CardExtras {
        adventure_spell: Some(Card(5565)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
