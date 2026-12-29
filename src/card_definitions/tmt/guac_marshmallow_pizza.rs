pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::Untap(Subject::Targets),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::gain_life(3)],
    )],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
