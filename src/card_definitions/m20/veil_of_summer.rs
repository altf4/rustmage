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
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::GrantControlledSpellsUncounterableThisTurn,
            Instruction::PlayerHexproofFromColorsThisTurn(&[ChoiceColor::Blue, ChoiceColor::Black]),
            Instruction::GrantPermanentGroupKeywords {
                filters: &[BattlefieldFilter {
                    kinds: 0,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                keywords: Keywords::hexproof_from_color(ChoiceColor::Blue)
                    .union(Keywords::hexproof_from_color(ChoiceColor::Black)),
            },
        ],
    ),
    ..CardRules::EMPTY
};
