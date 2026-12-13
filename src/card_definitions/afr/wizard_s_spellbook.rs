const ONE: ManaCost = ManaCost {
    generic: 1,
    ..ManaCost::ZERO
};

const GRAVE_SPELL: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 12,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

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
        targets: TargetPlan::Single(TargetSpec::one(GRAVE_SPELL)),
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
