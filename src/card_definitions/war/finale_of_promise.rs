// Direct typed behavior from the pinned Oracle and XMage sources.
const fn graveyard_spell(kinds: u8) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Graveyard,
        relation: 0,
        kinds,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}
const fn graveyard_role(base: &'static TargetRule) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::ManaValueAtMost {
            base,
            amount: AmountValue::ChosenX,
            maximum: None,
        },
        min: 0,
        max: 1,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            graveyard_role(&graveyard_spell(8)),
            graveyard_role(&graveyard_spell(4)),
        ]),
        &[
            Instruction::CastTargetedGraveyardFreeRemembering,
            Instruction::CopyRememberedResolutionSpells {
                minimum_x: 10,
                copies: 2,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
