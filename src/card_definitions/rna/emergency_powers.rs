pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ShuffleHandAndGraveyardThenDraw {
                players: PlayerSet::Each,
                amount: 7,
            },
            Instruction::ExileResolvingSpell,
            Instruction::IfCastDuringYourMainPhase { skip: 1 },
            Instruction::PutHandFilteredUpTo {
                filter: SearchFilter::Kinds(PERMANENT_KINDS),
                maximum: AmountValue::Fixed(7),
            },
        ],
    ),
    ..CardRules::EMPTY
};
