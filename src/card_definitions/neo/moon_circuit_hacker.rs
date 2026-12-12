pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 0,
        colored: [0, 1, 0, 0, 0, 0],
    })],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDraw { skip: 3 },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Not(&StatValue::SourceEnteredThisTurn)),
                minimum: 1,
                skip: 1,
            },
            Instruction::Discard(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
