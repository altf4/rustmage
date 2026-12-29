const PAID_TAP: ActivationCost = ActivationCost::mana_and_tap(generic(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            PAID_TAP,
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                PAID_TAP,
                one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Legendary,
                }),
                &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::MENACE,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
