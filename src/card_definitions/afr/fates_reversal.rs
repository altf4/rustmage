pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ]),
        ],
    ),

    ..CardRules::EMPTY
};
