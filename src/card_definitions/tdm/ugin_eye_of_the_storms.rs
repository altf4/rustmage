// Complete Oracle and pinned XMage implementation.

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
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::gain_life(3), Instruction::draw(1)],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::colorless(3))],
        ),
        ActivatedAbility::loyalty(
            -11,
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec {
                filter: SearchFilter::AllOf(&[SearchFilter::Colorless, SearchFilter::Nonland]),
                maximum: u64::MAX,
                destination: SearchDestination::ExileFreeThisTurn,
                tapped: false,
                reveal: false,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
