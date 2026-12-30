// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEFENDER,
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[
            Instruction::FightSource,
            Instruction::DelaySourceDiesThisTurn { ability: 0 },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::ReturnDepartedSourceTransformedUnderControl],
    )],
    ..CardRules::EMPTY
};
