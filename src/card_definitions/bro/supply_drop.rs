pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::grow(Subject::Targets, 2, 2)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
