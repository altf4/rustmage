const X: CardExtras = CardExtras {
    x_symbols: 1,
    ..CardExtras::EMPTY
};

const OWN_GRAVE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const fn grave_targets(constraint: TargetGroupConstraint) -> TargetPlan {
    TargetPlan::Single(TargetSpec {
        rule: TargetRule::Grouped {
            base: &OWN_GRAVE,
            constraint,
        },
        min: 0,
        max: usize::MAX,
    })
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        grave_targets(TargetGroupConstraint::DistinctManaValues),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ReturnToHandCounted,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 8,
                skip: 1,
            },
            Instruction::SetControllerLifeToStarting,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &X,
    ..CardRules::EMPTY
};
