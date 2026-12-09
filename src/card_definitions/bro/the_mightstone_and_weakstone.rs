pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Draw two cards",
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 2)],
            },
            SpellMode {
                text: "Give a creature -5/-5",
                targets: one(TargetRule::Creature),
                program: &[Instruction::Grow {
                    subject: Subject::Targets,
                    power: -5,
                    toughness: -5,
                }],
            },
        ])],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 0, 0, 2]),
            quality: &ManaQuality {
                restriction: ManaRestriction::ExceptNonArtifactSpells,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
