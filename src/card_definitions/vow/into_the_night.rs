pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::BecomeDayNight(DayNight::Night),
            Instruction::DiscardThenDraw {
                players: PlayerSet::Controller,
                count: DiscardCount::Any,
                bonus: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
