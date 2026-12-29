pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(1),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::in_your_graveyard(0),
                    name: "Frantic Inventory",
                }),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
