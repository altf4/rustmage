const fn target(zone: TargetZone, kinds: u16) -> TargetPlan {
    one(TargetRule::Object(ObjectTarget {
        zone,
        kinds,
        ..ObjectTarget::ANY
    }))
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Destroy an artifact",
            targets: target(TargetZone::Battlefield, ARTIFACT_KIND),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy an enchantment",
            targets: target(TargetZone::Battlefield, ENCHANTMENT_KIND),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Exile a card from a graveyard",
            targets: target(TargetZone::Graveyard, 0),
            program: &[Instruction::EXILE],
        },
        SpellMode::untargeted("Gain 4 life", &[Instruction::gain_life(4)]),
    ])])],
    ..CardRules::EMPTY
};
