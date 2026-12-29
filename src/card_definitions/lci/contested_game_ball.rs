const TREASURE: Card = Card::from_catalogue_id(5302);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CombatDamageToController,
        &[
            Instruction::GainControl {
                subject: Subject::Source,
                controller: PlayerSet::EventPlayer,
            },
            Instruction::Untap(Subject::Source),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::draw(1),
            Instruction::put_counters(Subject::Source, CounterKind::Point, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Point),
                minimum: 5,
                skip: 2,
            },
            Instruction::SacrificeSource,
            Instruction::create_tokens(TREASURE, 1),
        ],
    )],
    ..CardRules::EMPTY
};
