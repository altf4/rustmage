const fn target(zone: TargetZone, kinds: u8) -> TargetPlan {
    one(TargetRule::Object {
        zone,
        kinds,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Destroy an artifact",
                targets: target(TargetZone::Battlefield, 16),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "Destroy an enchantment",
                targets: target(TargetZone::Battlefield, 32),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "Exile a card from a graveyard",
                targets: target(TargetZone::Graveyard, 0),
                program: &[Instruction::Exile],
            },
            SpellMode {
                text: "Gain 4 life",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
