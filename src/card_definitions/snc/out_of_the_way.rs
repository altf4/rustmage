const GREEN_TARGET: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &object(0),
        predicate: &TargetPredicate::Colors(16),
    },
    discount: generic(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(0, GREEN_TARGET)],
    }],
    extras: &CardExtras {
        target_cost_reduction: Some(&GREEN_TARGET),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
