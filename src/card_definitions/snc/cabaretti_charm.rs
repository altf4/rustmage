const CREATURES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to target creature or planeswalker for each creature you control",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::Damage(AmountValue::Stat(CREATURES))],
        },
        SpellMode {
            text: "Creatures you control get +1/+1 and gain trample until end of turn",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        },
        SpellMode {
            text: "Create two Citizens",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(7240), 2)],
        },
    ]),
    ..CardRules::EMPTY
};
