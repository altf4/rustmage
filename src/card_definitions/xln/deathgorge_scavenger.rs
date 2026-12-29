// Direct typed rules from the pinned Oracle and XMage sources.
const EXILE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SelfEnters,
    targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
    program: &[
        Instruction::may(5),
        Instruction::ExileTargetsRemember,
        Instruction::IfRememberedExileMatches {
            filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
            skip: 1,
        },
        Instruction::gain_life(2),
        Instruction::IfRememberedExileMatches {
            filter: LibrarySelectionFilter::ExcludingKinds(CREATURE_KIND),
            skip: 1,
        },
        Instruction::grow(Subject::Source, 1, 1),
    ],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        EXILE,
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            ..EXILE
        },
    ],
    ..CardRules::EMPTY
};
