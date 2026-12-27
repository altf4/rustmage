const CREATE_ARMY: Instruction = Instruction::EnsureArmy {
    player: PlayerSet::Controller,
    token: Card::from_catalogue_id(11159),
};

const fn amass(amount: AmountValue) -> Instruction {
    Instruction::Amass {
        player: PlayerSet::Controller,
        amount,
        subtype: &["Zombie"],
        remember: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::RememberCount(AmountValue::Stat(StatValue::ControllerHandSize)),
            CREATE_ARMY,
            amass(AmountValue::RememberedCount),
        ],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
