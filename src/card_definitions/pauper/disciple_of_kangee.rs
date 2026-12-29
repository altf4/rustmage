pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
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
