const NONLAND: SacrificeFilter = SacrificeFilter {
    nonland: true,
    ..SacrificeFilter::ANY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::MENACE
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK)
        .union(Keywords::HEXPROOF),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::sacrifice(PlayerSet::Opponent, NONLAND, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnCraftedCreatureAttacking,
                players: PlayerSet::Controller,
                filter: NONLAND,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
        ],
    }],
    ..CardRules::EMPTY
};
