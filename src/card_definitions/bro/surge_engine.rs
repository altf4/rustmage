pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
            &[
                Instruction::RemoveKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::DEFENDER,
                },
                Instruction::GrantKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
            ],
        ),
        ActivatedAbility {
            guard: ActivationGuard::SourceLacksKeyword(Keywords::DEFENDER),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
                &[
                    Instruction::SetColors {
                        subject: Subject::Source,
                        colors: ColorValue::Fixed(colors::BLUE),
                        duration: AnimationDuration::Permanent,
                    },
                    Instruction::SetBaseStatsPermanent {
                        subject: Subject::Source,
                        power: Some(5),
                        toughness: Some(4),
                    },
                ],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::SourceHasColor(
                ChoiceColor::Blue,
            )),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2])),
                &[Instruction::draw(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
