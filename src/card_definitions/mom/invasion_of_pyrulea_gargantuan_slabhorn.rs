pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Scry(3),
            Instruction::RevealTopDrawIf(LibrarySelectionFilter::AnyOf(&[
                LibrarySelectionFilter::Kinds(2),
                LibrarySelectionFilter::DoubleFaced,
            ])),
        ],
    }],
    ..CardRules::EMPTY
};
