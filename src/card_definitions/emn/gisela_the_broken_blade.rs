// Typed rules from the complete pinned Oracle and XMage sources.
const PAIR: MeldPair = MeldPair {
    source: Card::from_catalogue_id(18064),
    partner: Card::from_catalogue_id(18048),
    combined: Card::from_catalogue_id(18162),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_END_STEP,
            guard: StepGuard::OwnSourceAndNamedCreature(PAIR.partner),
        },
        &[Instruction::MeldIfOwned(
            PAIR,
            MeldCondition::OwnedPair(rustmage_core::PermanentType::Creature),
        )],
    )],
    ..CardRules::EMPTY
};
