const CONTROLLED_ARTIFACT: TargetRule = TargetRule::your_permanent(ARTIFACT_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::ZERO),
            one(TargetRule::ManaValueExactly {
                base: &TargetRule::Filtered {
                    base: &CONTROLLED_ARTIFACT,
                    predicate: &TargetPredicate::Nontoken,
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            &[
                Instruction::ActivationX,
                Instruction::CopyTargetForSourceIncarnation,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
