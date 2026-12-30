pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnPermanentsWithoutKinds(LAND_KIND),
            Instruction::EndTurn,
        ],
    ),
    extras: &CardExtras {
        off_turn_spell_surcharge: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
