pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalOnce(&[
            SpellMode {
                text: "Draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            },
            SpellMode {
                text: "Each opponent loses 2 life and you gain 2 life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::LoseLife(PlayerSet::Opponent, 2),
                    Instruction::GainLife(PlayerSet::Controller, 2),
                ],
            },
            SpellMode {
                text: "This creature deals 3 damage to up to one other target creature or planeswalker.",
                targets: TargetPlan::Single(TargetSpec {
                    rule: TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1 | 64,
                        relation: -1,
                        other: true,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    min: 0,
                    max: 1,
                }),
                program: &[Instruction::Damage(3)],
            },
            SpellMode {
                text: "Exile this creature, then return it under an opponent's control.",
                targets: TargetPlan::NONE,
                program: &[Instruction::ExileBattlefieldSourceReturnToOpponent],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
