const THREE: ColorCount = ColorCount::Exactly(3);
const RESTRICTED: Mana = [2, 2, 2, 2, 2, 0];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(10),
                result: LibraryExile::Grant(ExileGrant {
                    access: ExileAccess::CastMatching(ExileCastColor::SpellColorCount(THREE)),
                    ..ExileGrant::cast(ExileWindow::ThisTurn)
                }),
            },
            Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(RESTRICTED),
                quality: &ManaQuality::restricted(ManaRestriction::SpellColorCount(THREE)),
            }),
        ],
    ),
    ..CardRules::EMPTY
};
