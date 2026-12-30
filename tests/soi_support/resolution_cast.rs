use rustmage_core::cards::{authored::CardRules, *};

pub(super) const ECHO: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::SharesNameWithCastSpell,
        })),
        program: &[Instruction::CastTargetedGraveyardPaid {
            spend_any_mana: false,
            exile_on_graveyard: false,
        }],
    }],
    ..CardRules::EMPTY
};

pub(super) const CHARGES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[])),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Charge, 1),
            Instruction::CastHandFreeAtManaValue {
                value: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                filter: CastFilter::InstantSorcery,
            },
        ],
    )],
    ..CardRules::EMPTY
};
