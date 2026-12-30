pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BLOCK,
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::ReturnDepartedSourceTransformedAttachedToTargetPermanent],
    }],
    ..CardRules::EMPTY
};
