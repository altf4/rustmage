const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(CREATURE)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Opponent,
            amount: 1,
            optional_skip: None,
            filter: CREATURE,
        }],
    }],
    ..CardRules::EMPTY
};
