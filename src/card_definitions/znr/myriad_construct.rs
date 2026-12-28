pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::StatIfKicked(StatValue::NonbasicLands(
                CastRelation::Opponent,
            )),
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: true,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SacrificeSource,
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(7505),
                amount: AmountValue::SourcePower,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
