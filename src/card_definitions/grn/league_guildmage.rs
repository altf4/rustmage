pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
            },
            one(TargetRule::ManaValueExactly {
                base: &TargetRule::your_spell(INSTANT_OR_SORCERY),
                amount: AmountValue::ChosenX,
                value: None,
            }),
            &[
                Instruction::ActivationX,
                Instruction::CopyTargetSpell {
                    group: 0,
                    retarget: true,
                    exceptions: CopyExceptions::NONE,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
