// Direct typed behavior from the paired Oracle and pinned XMage sources.
const PLUS: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(
        ActivationCost::loyalty(1),
        &[
            Instruction::draw(1),
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    )
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        PLUS,
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
                3,
            ))],
            ..PLUS
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(12125))],
            ..PLUS
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::UntapLands(2)],
    )],
    ..CardRules::EMPTY
};
