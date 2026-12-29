pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::copy_tokens_with(
                Subject::Source,
                1,
                CopyExceptions {
                    base: Some((1, 1)),
                    ..CopyExceptions::NONE
                },
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::FirstTargetedByController,
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Mouse")]),
                1,
                0,
            )],
        ),
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
