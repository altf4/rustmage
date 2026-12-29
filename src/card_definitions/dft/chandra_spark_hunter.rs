// Complete pinned Oracle/XMage: optional exact Vehicle animation, three loyalty modes and independent emblem.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ),
        program: &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::HASTE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(2),
                &[
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter::ARTIFACT,
                        amount: AmountValue::Fixed(1),
                        optional_skip: Some(1),
                    },
                    Instruction::draw(1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(0), &[Instruction::create_tokens(Card(5470), 1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(-7), &[Instruction::CreateEmblem(Card(5471))])
        },
    ],
    ..CardRules::EMPTY
};
