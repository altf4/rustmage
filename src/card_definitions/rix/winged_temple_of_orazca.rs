// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            )),
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::GrowByOwnPower(Subject::Targets),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
