const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Hand,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Gain trample and haste",
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                }],
            },
            SpellMode {
                text: "Fight an opposing creature",
                targets: one(TargetRule::OPPOSING_CREATURE),
                program: &[Instruction::FightSource],
            },
        ])],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 1, 0],
            generic: 2,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[
            Instruction::DESTROY,
            Instruction::ShuffleDiscardedSourceIntoLibrary,
            Instruction::draw(1),
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
