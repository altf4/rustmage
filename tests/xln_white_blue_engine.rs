use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BOTTOM_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            ),
            Instruction::PutSourceOnLibraryBottom,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn resolving_physical_spell_goes_to_its_owners_bottom_and_its_copy_only_gains_life() {
    let original_card = Card::from_name("Dread Summons").unwrap();
    let _rules = fixture_rules::activate(&[
        (original_card, &BOTTOM_SPELL),
        (Card::Shock, &COPY_SPELL),
    ]);
    let actor = Player::P0;
    let owner = actor.other();
    let mut game = scenario(actor);
    let previous_bottom = game.state.players[owner.index()].library[0];
    let spell = spawn(&mut game, owner, original_card, Zone::Exile);
    game.grant_exile_play_permission_with_expiry(
        actor,
        game.object_ref(spell),
        None,
        ExilePlayExpiry::WhileExiled,
    )
    .unwrap();
    act(&mut game, Action::AnnounceExile { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);

    let copier = spawn(&mut game, actor, Card::Shock, Zone::Hand);
    cast(&mut game, copier, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.stack.last().unwrap().is_copy);
    let actor_life = game.state.players[actor.index()].life;
    let owner_life = game.state.players[owner.index()].life;

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[actor.index()].life, actor_life + 4);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    assert_eq!(game.state.players[owner.index()].library[0], previous_bottom);

    settle(&mut game);
    assert_eq!(game.state.players[actor.index()].life, actor_life + 8);
    assert_eq!(game.state.players[owner.index()].life, owner_life);
    assert_eq!(game.object_view(spell).zone, Zone::Library);
    assert_eq!(game.state.players[owner.index()].library[0], spell);
    assert_eq!(game.state.players[owner.index()].library[1], previous_bottom);
}
