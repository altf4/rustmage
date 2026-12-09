// Directly authored from the pinned Oracle and XMage implementation.
const GRAVEYARD_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const GRAVEYARD_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            GRAVEYARD_CREATURE,
            TargetRule::Filtered {
                base: &GRAVEYARD_CARD,
                predicate: &TargetPredicate::Kinds(256),
            },
        ])),
        program: &[Instruction::ReturnToHand],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfCreatureDeath),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
