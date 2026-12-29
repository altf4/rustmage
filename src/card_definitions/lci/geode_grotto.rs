const TAP: ActivatedAbility = ActivatedAbility::TAP_RED;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 2,
                mana_component: true,
                ..TAP.cost
            },
            targets: one(TargetRule::CREATURE),
            program: &[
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
            sorcery: true,
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
