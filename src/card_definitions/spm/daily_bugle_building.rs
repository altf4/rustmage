const TAP: ActivationCost = ActivationCost::TAP;
const PAID_TAP: ActivationCost = ActivationCost {
    generic: 1,
    mana_component: true,
    ..TAP
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::untargeted(TAP, &[Instruction::AddMana(ManaProduction::colorless(1))]),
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
