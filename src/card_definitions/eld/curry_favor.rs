const KNIGHTS: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Knight"),
    basic: false,
    other: false,
    cards_only: false,
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLifeScaled(PlayerSet::Controller, KNIGHTS),
            Instruction::LoseLifeScaled(PlayerSet::Opponent, KNIGHTS),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10465)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
