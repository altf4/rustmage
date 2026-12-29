pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AnimatePermanentGroup {
                filters: &[BattlefieldFilter {
                    subtype: Some("Vehicle"),
                    ..BattlefieldFilter::YOURS
                }],
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            },
            Instruction::AttachAnyEquipmentToChosenSubtype("Dwarf"),
        ],
    ),
    ..CardRules::EMPTY
};
