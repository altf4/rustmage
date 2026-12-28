pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(1),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    },
                    name: "Frantic Inventory",
                }),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
