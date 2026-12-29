// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
            Instruction::grow_group(BattlefieldGroup::OPPOSING_CREATURES, -2, 0),
            Instruction::UnsuspectCreatures {
                filter: CreatureFilter::OPPONENTS,
            },
        ],
    ),
    ..CardRules::EMPTY
};
