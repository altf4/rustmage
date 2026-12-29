pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::OpponentCastSpellWithAnyColorThisTurn(&[
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                ]),
                skip: 1,
            },
            Instruction::draw(1),
            Instruction::GrantControlledSpellsUncounterableThisTurn,
            Instruction::PlayerHexproofFromColorsThisTurn(&[ChoiceColor::Blue, ChoiceColor::Black]),
            Instruction::affect_group(
                &[BattlefieldFilter::YOURS],
                BattlefieldGroupEffect::Grant(
                    Keywords::hexproof_from_color(ChoiceColor::Blue)
                        .union(Keywords::hexproof_from_color(ChoiceColor::Black)),
                ),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
