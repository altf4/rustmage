pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::BecomeDayNight(DayNight::Night),
            Instruction::DiscardAnyDraw {
                players: PlayerSet::Controller,
                bonus: 1,
                required_all: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
