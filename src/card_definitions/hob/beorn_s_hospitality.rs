// The self-granted characteristic setter is layer7b, not a CDA (CR604.3a).
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2])),
        &[
            Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
            ),
            Instruction::AddCreatureTypes {
                subject: Subject::Source,
                types: &["Bear"],
            },
            Instruction::GrantPermanentSelfAbility(
                crate::engine::SelfGrantedAbilityKind::ControllerLandStats,
            ),
        ],
    )],
    ..CardRules::EMPTY
};
