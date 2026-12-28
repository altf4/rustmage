// Direct typed rules from the pinned Oracle and XMage sources.
const EXILE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SelfEnters,
    targets: one(TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 0,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }),
    program: &[
        Instruction::May { skip: 5 },
        Instruction::ExileTargetsRemember,
        Instruction::IfRememberedExileMatches {
            filter: LibrarySelectionFilter::Kinds(1),
            skip: 1,
        },
        Instruction::GainLife(PlayerSet::Controller, 2),
        Instruction::IfRememberedExileMatches {
            filter: LibrarySelectionFilter::ExcludingKinds(1),
            skip: 1,
        },
        Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: 1,
        },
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
