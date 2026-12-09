//! BRO casting restrictions and source-specific exile and free-cast permissions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use std::num::NonZeroU32;

const WAKE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitNoncreatureCastingThisTurn],
    ),
    ..CardRules::EMPTY
};
const MULTIVERSE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OwnTurnFreeHandOrLibraryTop],
    }],
    ..CardRules::EMPTY
};
const TAX: NonZeroU32 = NonZeroU32::new(2).unwrap();
const PARTITION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::ExileTargetsPlayForOwnersWithOpponentSurcharge(
            TAX,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn noncreature_lock_applies_to_both_players_and_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &WAKE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let effect = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    let own = put(&mut game, p, "Shock", Zone::Hand);
    let theirs = put(&mut game, p.other(), "Shock", Zone::Hand);
    let creature = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, effect, None);
    settle(&mut game);
    assert!(game.observe(p).noncreature_casting_prohibited);
    assert!(game.observe(p.other()).noncreature_casting_prohibited);
    reject(&mut game, Action::AnnounceCast { card: own });
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: theirs });
    settle(&mut game);
    game.finish_cleanup();
    assert!(!game.observe(p).noncreature_casting_prohibited);
    game.state.active = p;
    game.state.priority = p;
    game.state.step = Step::Main1;
    game.state.players[p.index()].mana[3] = 1;
    cast(&mut game, own, Some(Target::Player(p.other())));
}

#[test]
fn hand_or_top_share_a_use_only_at_commit_and_each_provider_is_independent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MULTIVERSE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let hand = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let top = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    game.state.players[p.index()].mana = [0; 6];
    let free = |card, permission| Action::AnnounceFreeFromPermission {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        permission,
    };
    let before = game.snapshot();
    let mut other = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &free(top, first))
        .unwrap();
    act(&mut game, free(top, first));
    other.apply_index(p, other.revision(), index).unwrap();
    assert_eq!(game.snapshot(), other.snapshot());
    pay(&mut game);
    settle(&mut game);
    reject(&mut game, free(hand, first));
    act(&mut game, free(hand, second));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(p).used_free_hand_permissions, [first, second]);
    other.restore(&before).unwrap();
    act(&mut other, free(hand, first));
    pay(&mut other);
    settle(&mut other);
    reject(&mut other, free(top, first));
    other.state.active = p.other();
    other.state.priority = p;
    reject(&mut other, free(top, second));
}

#[test]
fn owner_exile_permission_taxes_opponents_and_remains_independent_of_control() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &PARTITION)]);
    let p = Player::P0;
    for owner in [p, p.other()] {
        let mut game = scenario(p);
        let effect = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
        let target = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
        game.state.objects[target as usize].controller = owner.other();
        cast(&mut game, effect, Some(Target::Card(target)));
        settle(&mut game);
        let object = game.object_ref(target);
        let grant = game
            .state
            .exile_permissions
            .iter()
            .find(|row| row.object == object)
            .unwrap();
        assert_eq!(grant.player, owner);
        assert_eq!(grant.play_surcharge, (owner != p).then_some(TAX));
        game.state.active = owner;
        game.state.priority = owner;
        game.state.players[owner.index()].mana = [0, 0, 0, 0, 1, 1];
        let taxed = Action::AnnounceTaxedExile {
            object,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
            surcharge: TAX,
        };
        if owner == p {
            reject(&mut game, taxed);
            act(&mut game, Action::AnnounceExile { card: target });
        } else {
            reject(&mut game, taxed.clone());
            reject(&mut game, Action::AnnounceExile { card: target });
            game.state.players[owner.index()].mana[5] += 2;
            act(&mut game, taxed);
        }
        pay(&mut game);
        assert_eq!(game.state.players[owner.index()].mana, [0; 6]);
        settle(&mut game);
        assert_eq!(game.object_view(target).controller, owner);
    }
}
