const ALTERNATIVE: ManaCost = ManaCost {
    generic: 1,
    colored: [0, 0, 1, 0, 0, 0],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 65,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::Exile,
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};
