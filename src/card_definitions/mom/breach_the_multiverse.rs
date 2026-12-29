pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Each, 10),
            Instruction::ChooseGraveyardReturnFromEach {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
            },
            Instruction::AddControlledCreatureTypes(&["Phyrexian"]),
        ],
    ),
    ..CardRules::EMPTY
};
