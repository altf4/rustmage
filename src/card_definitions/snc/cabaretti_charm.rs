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
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Modal(&[
            SpellMode {
                text: "Deal damage to target creature or planeswalker for each creature you control",
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1 | 64,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                })),
                program: &[Instruction::DamageScaled(AmountValue::Stat(CREATURES))],
            },
            SpellMode {
                text: "Creatures you control get +1/+1 and gain trample until end of turn",
                targets: TargetPlan::NONE,
                program: &[Instruction::BoostControlledPermanents {
                    filter: ControlledPermanentFilter {
                        all_kinds: 1,
                        ..ControlledPermanentFilter::ANY
                    },
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                    keywords: Keywords::TRAMPLE,
                }],
            },
            SpellMode {
                text: "Create two Citizens",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    token: Card(7240),
                    amount: 2,
                    tapped: false,
                }],
            },
        ])],
    ),
    ..CardRules::EMPTY
};
