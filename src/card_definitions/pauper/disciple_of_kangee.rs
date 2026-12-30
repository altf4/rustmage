pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::BLUE),
        one(TargetRule::CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(colors::BLUE),
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    )],
    ..CardRules::EMPTY
};
