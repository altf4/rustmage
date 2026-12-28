pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Opponent,
            filter: SacrificeFilter::ANY,
            amount: 1,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
