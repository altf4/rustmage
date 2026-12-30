pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Multicolored,
                ordinal: None,
            },
        },
        &[
            Instruction::may(1),
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN).with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::any_color(3))],
    )],
    ..CardRules::EMPTY
};
