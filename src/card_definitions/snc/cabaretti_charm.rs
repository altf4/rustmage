const CREATURES: StatValue = StatValue::Count(CountFilter::controlled(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to target creature or planeswalker for each creature you control",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage_amount(AmountValue::Stat(CREATURES))],
        },
        SpellMode::untargeted(
            "Creatures you control get +1/+1 and gain trample until end of turn",
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
        SpellMode::untargeted(
            "Create two Citizens",
            &[Instruction::create_tokens(Card(7240), 2)],
        ),
    ]),
    ..CardRules::EMPTY
};
