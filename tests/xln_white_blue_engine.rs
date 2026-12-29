use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BOTTOM_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            ),
            Instruction::PutSourceInLibrary {
                origin: Zone::Stack,
                position: LibraryPosition::Bottom,
            },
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
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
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
    let _rules =
        fixture_rules::activate(&[(original_card, &BOTTOM_SPELL), (Card::Shock, &COPY_SPELL)]);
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
    assert_eq!(
        game.state.players[owner.index()].library[0],
        previous_bottom
    );

    settle(&mut game);
    assert_eq!(game.state.players[actor.index()].life, actor_life + 8);
    assert_eq!(game.state.players[owner.index()].life, owner_life);
    assert_eq!(game.object_view(spell).zone, Zone::Library);
    assert_eq!(game.state.players[owner.index()].library[0], spell);
    assert_eq!(
        game.state.players[owner.index()].library[1],
        previous_bottom
    );
}

const GRAVEYARD_LOCK: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastFromGraveyardProhibited,
            StaticAbilityFragment::GraveyardActivationsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_restriction_blocks_printed_and_granted_activations_but_preserves_triggers() {
    let artifacts_borrower = Card::from_name("Mishra, Tamer of Mak Fawa").unwrap();
    let lock = Card::from_name("Leyline of the Void").unwrap();
    let _rules = fixture_rules::activate(&[(lock, &GRAVEYARD_LOCK)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let printed = put(&mut game, player, "Combat Courier", Zone::Graveyard);
        let on_field = put(&mut game, player, "Combat Courier", Zone::Battlefield);
        let recipient = put(&mut game, player, "Prophetic Prism", Zone::Graveyard);
        let giver = spawn(&mut game, player, artifacts_borrower, Zone::Battlefield);
        let gravecast = put(&mut game, player, "Think Twice", Zone::Graveyard);
        let unearth = Action::AnnounceActivate {
            card: printed,
            ability: 1,
            counter_payment: Counters::default(),
        };
        let on_field_draw = Action::AnnounceActivate {
            card: on_field,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let granted = Action::AnnounceGraveyardGrant {
            source: game.object_ref(recipient),
            grantor: game.object_ref(giver),
            ability: 0,
        };
        let flashback = Action::AnnounceFlashback { card: gravecast };
        assert!(game.legal_actions().contains(&unearth));
        assert!(game.legal_actions().contains(&granted));
        assert!(game.legal_actions().contains(&flashback));

        let provider = spawn(&mut game, player.other(), lock, Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        game.grant_graveyard_permission(player, game.object_ref(land), GraveyardCastKind::Play);
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: land })
        );
        assert!(game.legal_actions().contains(&on_field_draw));
        for action in [&unearth, &granted, &flashback] {
            assert!(!game.legal_actions().contains(action));
            reject(&mut game, (*action).clone());
        }

        let narcomoeba = put(&mut game, player, "Narcomoeba", Zone::Library);
        game.move_object(narcomoeba, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(narcomoeba).zone, Zone::Graveyard);
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.object_view(narcomoeba).zone, Zone::Battlefield);

        let exact_lock = game.object_ref(provider);
        game.remove_abilities_exact(
            &[exact_lock],
            exact_lock,
            player.other(),
            AnimationDuration::EndOfTurn,
        );
        for action in [unearth, granted, flashback] {
            let mut raw = game.clone();
            let mut indexed = game.clone();
            let index = game
                .legal_actions()
                .iter()
                .position(|offered| *offered == action)
                .unwrap();
            indexed.apply_index(player, game.revision(), index).unwrap();
            act(&mut raw, action);
            assert_eq!(raw.snapshot(), indexed.snapshot());
        }
    }
}

const TREASURE: Card = Card::from_catalogue_id(5302);
const COUNTER_FOR_VALUE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
        &[
            Instruction::RememberCount(AmountValue::TargetSpellManaValue(0)),
            Instruction::Counter,
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: TREASURE,
                amount: AmountValue::RememberedCount,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn treasure_count(game: &Game, player: Player) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|row| {
            row.zone == Zone::Battlefield && row.controller == player && row.card == TREASURE
        })
        .count()
}

#[test]
fn target_spell_mana_value_is_sampled_from_the_exact_packet_before_countering() {
    let swindle = Card::from_name("Cancel").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &COPY_SPELL), (swindle, &COUNTER_FOR_VALUE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let original = put(&mut game, player, "Dread Summons", Zone::Hand);
    let copier = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let first_counter = spawn(&mut game, player, swindle, Zone::Hand);
    let second_counter = spawn(&mut game, player, swindle, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: original });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 4);
    cast(&mut game, copier, Some(Target::Spell(original)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copy_id = copy.id;

    cast(&mut game, first_counter, Some(Target::Stack(copy_id)));
    let mut uncounterable = game.clone();
    let mut stale = game.clone();
    uncounterable.mark_spell_uncounterable(copy_id);
    assert!(stale.counter_stack_item(copy_id, false));

    act(&mut uncounterable, Action::Pass);
    act(&mut uncounterable, Action::Pass);
    assert_eq!(uncounterable.state.stack.last().unwrap().id, copy_id);
    assert_eq!(treasure_count(&uncounterable, player), 4);

    act(&mut stale, Action::Pass);
    act(&mut stale, Action::Pass);
    assert_eq!(treasure_count(&stale, player), 0);

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.object_view(original).zone, Zone::Stack);
    assert_eq!(treasure_count(&game, player), 4);
    cast(&mut game, second_counter, Some(Target::Spell(original)));
    settle(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert_eq!(treasure_count(&game, player), 8);
}
