const ONE: ManaCost = ManaCost {
    generic: 1,
    ..ManaCost::ZERO
};

const GRAVE_SPELL: TargetRule = TargetRule::graveyard(INSTANT_OR_SORCERY, TargetRelation::Any);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        once_per_turn: false,
        targets: one(GRAVE_SPELL),
        program: &[
            Instruction::ExileTargetForLinkedCopy,
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::CopyRememberedCardMayCast { alternative: None },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::CopyRememberedCardMayCast {
                alternative: Some(ONE),
            },
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    }],
    ..CardRules::EMPTY
};
