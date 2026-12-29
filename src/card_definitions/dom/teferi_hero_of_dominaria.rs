// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::draw(1),
                Instruction::schedule_next(TriggerStep::End, 0),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
                3,
            ))],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(12125))],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::UntapLands(2)],
    )],
    ..CardRules::EMPTY
};
