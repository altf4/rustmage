const CAST_SACRIFICE: SacrificeFilter = SacrificeFilter {
    kinds: CREATURE_KIND | ENCHANTMENT_KIND,
    ..SacrificeFilter::ANY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    tokens: Some(false),
                    ..CAST_SACRIFICE
                },
                1,
            ),
            Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: CREATURE_KIND,
                    tokens: Some(false),
                    ..CAST_SACRIFICE
                },
                1,
            ),
        ],
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(CAST_SACRIFICE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
