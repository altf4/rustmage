pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5241), 2),
            Instruction::grant_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Human")]),
                Keywords::HASTE,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
