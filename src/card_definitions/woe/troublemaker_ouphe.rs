pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBargained,
        targets: one(TargetRule::opposing_permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        program: &[Instruction::EXILE],
    }],
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
