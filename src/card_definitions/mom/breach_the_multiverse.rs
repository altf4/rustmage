pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Each, 10),
            Instruction::ChooseGraveyardReturnFromEach { kinds: 1 | 64 },
            Instruction::AddControlledCreatureTypes(&["Phyrexian"]),
        ],
    ),
    ..CardRules::EMPTY
};
