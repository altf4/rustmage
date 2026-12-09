pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnPermanentsWithoutKinds(2),
            Instruction::EndTurn,
        ],
    ),
    extras: &CardExtras {
        off_turn_spell_surcharge: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
