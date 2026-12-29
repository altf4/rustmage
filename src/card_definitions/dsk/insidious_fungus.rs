// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 2,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: true,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target artifact.",
                targets: one(TargetRule::ARTIFACT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Destroy target enchantment.",
                targets: one(TargetRule::ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Draw a card. Then you may put a land card from your hand onto the battlefield tapped.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::draw(1),
                    Instruction::MayPutHandLand {
                        tapped: true,
                        skip: 0,
                    },
                ],
            },
        ])],
        sorcery: false,
        once_per_turn: false,
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
