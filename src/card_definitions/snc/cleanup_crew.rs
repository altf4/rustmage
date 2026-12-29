const fn target(zone: TargetZone, kinds: u16) -> TargetPlan {
    one(TargetRule::Object(ObjectTarget {
        zone,
        kinds,
        ..ObjectTarget::ANY
    }))
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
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
            SpellMode {
                text: "Gain 4 life",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(4)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
