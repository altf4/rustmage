// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(1, TargetRule::CREATURE),
                &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DOUBLE_STRIKE,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                TargetPlan::between(1, 2, TargetRule::Any),
                &[Instruction::DamageDivided {
                    total: AmountValue::Fixed(2),
                    remember_creatures: false,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
                    2,
                    false,
                ))],
            )
        },
    ],
    ..CardRules::EMPTY
};
