pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
                one(TargetRule::CREATURE),
                &[
                    Instruction::Grow {
                        subject: Subject::Targets,
                        amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(
                            ARTIFACT_KIND,
                        ))),
                        power: 1,
                        toughness: 0,
                    },
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::HASTE,
                    },
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
