use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const COLORS: Mana = [1, 1, 1, 1, 1, 0];
const FOUR: Mana = [0, 0, 0, 0, 0, 4];
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControllerCannotCastPermanentSpells],
}];
const SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 4,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Fixed(COLORS)),
            Instruction::CopyNextSpell { ability: 0 },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedSpellCastAny,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileUntilLesserInstantSorceryCastFreeThisTurn],
    }],
    ..CardRules::EMPTY
};
const SCALABLE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsPutIntoExile,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            kind: CounterKind::Book,
            subject: Subject::Source,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

fn mana(source: CardId) -> Action {
    Action::ActivateMana {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
        payment: FOUR,
        production: COLORS,
    }
}
fn free(card: CardId) -> Action {
    Action::AnnounceExileFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}
fn drain(game: &mut Game) {
    for _ in 0..128 {
        if game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
        {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("delayed and exile triggers did not finish");
}

#[test]
fn mana_funding_captures_the_pending_casts_x_and_publicly_exiles_every_intervening_card() {
    let codex = Card::from_name("Gilded Lotus").unwrap();
    let _fixture = fixture_rules::activate(&[
        (codex, &SOURCE),
        (Card::Shock, &SCALABLE),
        (Card::HillGiant, &OBSERVER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Gilded Lotus", Zone::Battlefield);
    let watcher = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    let hit = put(&mut game, p, "Opt", Zone::Library);
    let equal = put(&mut game, p, "Divination", Zone::Library);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let land = put(&mut game, p, "Island", Zone::Library);
    game.state.players[p.index()].mana = FOUR;
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    let root = game.snapshot();
    let mut partial = game.clone();
    act(&mut partial, mana(source));
    assert_eq!(partial.observe(p).delayed_spell_copies.len(), 1);
    partial.restore(&root).unwrap();
    assert_eq!(partial.snapshot(), game.snapshot());
    act(&mut game, mana(source));
    pay(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.observe(p).delayed_spell_copies.is_empty());
    let original = game.state.stack[0].id;
    game.counter_stack_item(original, false);
    game.move_object(source, Zone::Graveyard);
    let mut replay = game.clone();
    drain(&mut game);
    drain(&mut replay);
    assert_eq!(replay.snapshot(), game.snapshot());
    assert_eq!(game.counter_count(watcher, CounterKind::Book), 4);
    assert_eq!(game.object_view(hit).zone, Zone::Exile);
    let bottom = &game.state.players[p.index()].library[..3];
    assert!([land, creature, equal].iter().all(|id| bottom.contains(id)));
    assert!(game.legal_actions().contains(&free(hit)));
    let mut stale = game.clone();
    stale.move_object(hit, Zone::Hand);
    stale.move_object(hit, Zone::Exile);
    reject(&mut stale, free(hit));
    let mut expired = game.clone();
    expired.state.step = Step::End;
    expired.give_priority();
    act(&mut expired, Action::Pass);
    act(&mut expired, Action::Pass);
    assert!(!expired.has_exile_free_permission(p, hit));
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, free(hit));
    pay(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Stack);
}

#[test]
fn permanent_spell_ban_applies_to_the_chosen_spell_face_and_allows_land_plays() {
    let codex = Card::from_name("Gilded Lotus").unwrap();
    let _fixture = fixture_rules::activate(&[(codex, &SOURCE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Gilded Lotus", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Exile);
    game.grant_exile_free_permission_until_end(p, game.object_ref(bear));
    let adventure = put(
        &mut game,
        p,
        "Heartflame Duelist // Heartflame Slash",
        Zone::Hand,
    );
    let land = put(&mut game, p, "Plains", Zone::Hand);
    reject(&mut game, free(bear));
    reject(&mut game, Action::AnnounceCast { card: adventure });
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceAdventure { card: adventure })
    );
    assert!(
        game.legal_actions()
            .contains(&Action::PlayLand { card: land })
    );
    let mut removed = game.clone();
    let reference = removed.object_ref(source);
    removed.remove_abilities_exact(&[reference], reference, p, AnimationDuration::EndOfTurn);
    assert!(removed.legal_actions().contains(&free(bear)));
    game.move_object(source, Zone::Hand);
    assert!(game.legal_actions().contains(&free(bear)));
}

#[test]
fn separate_mana_activations_each_exile_and_return_the_whole_library_when_there_is_no_hit() {
    let codex = Card::from_name("Gilded Lotus").unwrap();
    let _fixture = fixture_rules::activate(&[
        (codex, &SOURCE),
        (Card::Shock, &SCALABLE),
        (Card::HillGiant, &OBSERVER),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let observer = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    for _ in 0..2 {
        let source = put(&mut game, p, "Gilded Lotus", Zone::Battlefield);
        act(&mut game, mana(source));
    }
    assert_eq!(game.observe(p).delayed_spell_copies.len(), 2);
    put(&mut game, p, "Opt", Zone::Library);
    let original = game.state.players[p.index()].library.clone();
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 0 });
    pay(&mut game);
    drain(&mut game);
    assert_eq!(
        game.counter_count(observer, CounterKind::Book),
        (2 * original.len()) as u64
    );
    let mut returned = game.state.players[p.index()].library.clone();
    let mut expected = original;
    returned.sort_unstable();
    expected.sort_unstable();
    assert_eq!(returned, expected);
    assert!(game.observe(p).delayed_spell_copies.is_empty());
    assert!(game.state.exile_permissions.is_empty());
}

#[test]
fn a_found_sorcery_becomes_castable_only_when_normal_timing_allows_it() {
    let codex = Card::from_name("Gilded Lotus").unwrap();
    let _fixture = fixture_rules::activate(&[(codex, &SOURCE), (Card::Shock, &SCALABLE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Gilded Lotus", Zone::Battlefield);
    act(&mut game, mana(source));
    let hit = put(&mut game, p, "Divination", Zone::Library);
    let original = put(&mut game, p, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: original });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(hit).zone, Zone::Exile);
    assert!(game.has_exile_free_permission(p, hit));
    assert_eq!(game.object_view(original).zone, Zone::Stack);
    reject(&mut game, free(hit));
    drain(&mut game);
    assert!(game.legal_actions().contains(&free(hit)));
}
