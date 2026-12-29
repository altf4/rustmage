// Complete Oracle and pinned XMage implementation.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
const COLORED_PERMANENT: TargetSpec = TargetSpec::up_to(
    1,
    TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Colors(colors::ALL),
    },
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCast,
            targets: TargetPlan::Single(COLORED_PERMANENT),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Colorless,
                ordinal: None,
            },
            targets: TargetPlan::Single(COLORED_PERMANENT),
            program: &[Instruction::EXILE],
        },
    ],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(2),
                &[Instruction::gain_life(3), Instruction::draw(1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(0),
                &[Instruction::AddMana(ManaProduction::colorless(3))],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-11),
                &[Instruction::search(SearchSpec {
                    filter: SearchFilter::AllOf(&[SearchFilter::Colorless, SearchFilter::Nonland]),
                    maximum: u64::MAX,
                    destination: SearchDestination::ExileFreeThisTurn,
                    tapped: false,
                    reveal: false,
                })],
            )
        },
    ],
    ..CardRules::EMPTY
};
