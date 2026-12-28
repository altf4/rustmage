const OWN_CREATURES: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::ManaValueAtMost {
                base: &TargetRule::Grouped {
                    base: &OWN_CREATURES,
                    constraint: TargetGroupConstraint::DistinctManaValues,
                },
                amount: AmountValue::ChosenX,
                maximum: None,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
