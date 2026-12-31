const ADD_LORE: &[Instruction] = &[Instruction::put_counters(
    Subject::Source,
    CounterKind::Lore,
    1,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        ADD_LORE,
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            ADD_LORE,
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::WHITE),
            &[Instruction::AnimateSourceWithAbility {
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Monk", "Avatar"]),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                kind: crate::engine::SelfGrantedAbilityKind::SourceCounterStats(CounterKind::Lore),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
