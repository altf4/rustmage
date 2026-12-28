pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnToHand,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::LAND,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
