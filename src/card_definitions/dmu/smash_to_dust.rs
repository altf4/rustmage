pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy target creature with defender.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::DEFENDER),
            })),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Smash to Dust deals 1 damage to each creature your opponents control.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayerPermanents {
                players: PlayerSet::Opponent,
                kinds: 1,
                amount: AmountValue::Fixed(1),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
