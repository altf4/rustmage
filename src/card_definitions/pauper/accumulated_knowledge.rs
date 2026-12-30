pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(1),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::graveyard(CastRelation::Any, 0),
                    name: "Accumulated Knowledge",
                }),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
