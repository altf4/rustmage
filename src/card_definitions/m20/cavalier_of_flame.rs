const LANDS_IN_GRAVEYARD: CountFilter = CountFilter::in_your_graveyard(LAND_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::HASTE,
            },
        )],
    )],
    triggers: &[
        TriggeredAbility::enters(&[Instruction::DiscardThenDraw {
            players: PlayerSet::Controller,
            count: DiscardCount::Any,
            bonus: 0,
        }]),
        TriggeredAbility::dies(&[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Opponent,
                kinds: PLANESWALKER_KIND,
            },
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Stat(StatValue::Count(LANDS_IN_GRAVEYARD)),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        )]),
    ],
    ..CardRules::EMPTY
};
