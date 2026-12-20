const COLORLESS: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    exhaust: false,
    cycling: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: 1 | 4 | 8,
                    amount: 1,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellSubtypeAny(&["Knight", "Equipment"]),
                    retention: ManaRetention::Step,
                    spell_bonus: ManaSpellBonus::None,
                },
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
