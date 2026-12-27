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
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnToHand,
            CREATE_ARMY,
            amass(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
