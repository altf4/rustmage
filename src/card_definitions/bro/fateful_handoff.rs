pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(1 | 16)),
        &[
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::TargetPermanentManaValue(0),
            ),
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Opponent,
            },
        ],
    ),
    ..CardRules::EMPTY
};
