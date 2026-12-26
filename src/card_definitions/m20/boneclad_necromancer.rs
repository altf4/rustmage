pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::May { skip: 3 },
            Instruction::ExileTargetsRemember,
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::Any,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5258),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
