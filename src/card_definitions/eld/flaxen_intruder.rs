pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(object(16 | 32)),
            program: &[Instruction::DESTROY],
        },
    ],
    extras: &CardExtras {
        adventure_identity: Some("Flaxen Intruder // Welcome Home"),
        adventure_spell: Some(Card::from_catalogue_id(10519)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
