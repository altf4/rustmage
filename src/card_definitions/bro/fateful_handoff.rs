pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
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
