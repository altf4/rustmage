pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
